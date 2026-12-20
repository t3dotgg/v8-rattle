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
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_0af5;
use crate::lib::__hash_table::{__Cr_op_eq_T_T_6fbb5, __Cr_op_ne_T_T_abc4b};
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::__vector::vector::vector_ObjectData;
use crate::lib::sstream::stringstream;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_Tagged_Map_b899};
use crate::lib::unordered_set::{unordered_set_21b2, unordered_set_usize};
use crate::opaque::{GCEpochTag, HeapObjectSizeTag};
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{CmpLEImpl, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::{StrongAlias, op_shl};
use crate::src::base::vector::base_Vector_02473;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    TrustedPointerMode, kAcquireLoad, kDoubleSize, kEmbedderDataSlotSize, kSizetSize, kSystemPointerSize, kTaggedSize,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::CountLeadingZeros_usize_64;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectIterator};
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_state::NonAtomicMarkingState;
use crate::src::heap::visit_object::VisitObject;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_HeapObject_Tagged, Cast_HeapObject_Object_Tagged, TrustedCast_Tagged_HeapObject,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindIsOptimizedJSFunction, code_kind};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::contexts::Context;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryShape,
};
use crate::src::objects::feedback_vector::{FeedbackMetadataIterator, FeedbackSlotKind, FeedbackVector, feedback_slot_kind};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::IsAny;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TaggedArrayBase_bb52, WeakArrayList};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, IsCell_Tagged_HeapObject, IsExternalString, IsFixedArrayExact, IsFixedArrayExact_Tagged_HeapObject,
    IsHeapNumber_Tagged_HeapObject, IsJSArray_Tagged_HeapObject, IsJSCollection, IsJSFunction_Tagged_HeapObject,
    IsJSGlobalObject_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsNativeContext_Tagged_HeapObject,
    IsSeqString_Tagged_HeapObject, IsString, IsWeakArrayList, IsWeakFixedArray, IsWeakFixedArray_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    InstanceType, IsAllocationSite_InstanceType, IsAnyWasmObjectMap, IsArrayBoilerplateDescription_InstanceType,
    IsBytecodeArray_InstanceType, IsContext_InstanceType, IsDescriptorArray_InstanceType,
    IsExternalString_InstanceType, IsFeedbackVector_InstanceType, IsFixedArrayExact_InstanceType,
    IsFunctionTemplateInfo_InstanceType, IsInstructionStream_InstanceType, IsJSGlobalObject_InstanceType,
    IsJSObject_InstanceType, IsMap_InstanceType, IsScript_InstanceType, IsSharedFunctionInfo_InstanceType,
    IsTrustedObject_InstanceType,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collection::JSCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::literal_objects::ArrayBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::{Object, OutsideSandboxOrInReadonlySpace};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsInaccessible, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::property_location;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{ExternalPointerSlot, TrustedPointerSlot, internal_kSlotDataSize_4d82c};
use crate::src::objects::string::{ExternalString, SeqString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::ostreams::{internal_PrintCollection_T_186_9badd, op_shl_usize_ptr};
use crate::src::utils::utils::PrintF;
use rt::offset_of;

pub static object_stats_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldStatsCollector {
    pub base: ObjectVisitorWithCageBases,
    pub field_stats_cache_: unordered_map_Tagged_Map_b899,
    pub heap_: *mut Heap,
    pub tagged_fields_count_: *mut usize,
    pub embedder_fields_count_: *mut usize,
    pub inobject_smi_fields_count_: *mut usize,
    pub boxed_double_fields_count_: *mut usize,
    pub string_data_count_: *mut usize,
    pub raw_fields_count_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldStatsCollector_vtable {
    pub destroy: unsafe fn(*mut FieldStatsCollector),
    pub delete: unsafe fn(*mut FieldStatsCollector),
    pub VisitPointers: unsafe fn(*mut FieldStatsCollector, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut FieldStatsCollector, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut FieldStatsCollector, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut FieldStatsCollector, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut FieldStatsCollector, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut FieldStatsCollector, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut FieldStatsCollector, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut FieldStatsCollector, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut FieldStatsCollector, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut FieldStatsCollector, usize),
}

pub static FieldStatsCollector_VTABLE: rt::Const<(rt::VTable<FieldStatsCollector_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldStatsCollector_vtable {
            destroy: FieldStatsCollector::dtor,
            delete: |p0| unsafe {
                FieldStatsCollector::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                FieldStatsCollector::VisitPointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                FieldStatsCollector::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                FieldStatsCollector::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe { FieldStatsCollector::VisitCodeTarget(p0, rt::same_bytes(p1), p2) },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                FieldStatsCollector::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe { FieldStatsCollector::VisitMapPointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl FieldStatsCollector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FieldStatsCollector_VTABLE.0.0.slots as *const rt::Table;
        unordered_map_Tagged_Map_b899::__Cr_dtor_0fbf7(&raw mut (*this).field_stats_cache_);
        ObjectVisitorWithCageBases::dtor(this as *mut ObjectVisitorWithCageBases);
    }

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
            base: ObjectVisitorWithCageBases::new(heap),
            field_stats_cache_: unordered_map_Tagged_Map_b899::new(),
            heap_: heap,
            tagged_fields_count_: tagged_fields_count,
            embedder_fields_count_: embedder_fields_count,
            inobject_smi_fields_count_: inobject_smi_fields_count,
            boxed_double_fields_count_: boxed_double_fields_count,
            string_data_count_: string_data_count,
            raw_fields_count_: raw_fields_count,
        };
        this.base.base.vptr = &raw const FieldStatsCollector_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn RecordStats(this: *mut Self, host: Tagged_HeapObject) {
        let old_pointer_fields_count = *(*this).tagged_fields_count_;
        VisitObject(Heap::isolate((*this).heap_), host, this as *mut ObjectVisitor);
        let mut tagged_fields_count_in_object = (*(*this).tagged_fields_count_).wrapping_sub(old_pointer_fields_count);
        let object_size_in_words = HeapObject::Size(host.op_arrow()) / kTaggedSize;
        let mut raw_fields_count_in_object =
            (object_size_in_words as usize).wrapping_sub(tagged_fields_count_in_object);
        if IsJSObject_Tagged_HeapObject(host) {
            let field_stats = Self::GetInobjectFieldStats(this, HeapObject::map(host.op_arrow()));
            // Embedder fields are already included into pointer words.
            tagged_fields_count_in_object =
                tagged_fields_count_in_object.wrapping_sub(field_stats.embedded_fields_count_() as usize);
            *(*this).tagged_fields_count_ =
                (*(*this).tagged_fields_count_).wrapping_sub(field_stats.embedded_fields_count_() as usize);
            *(*this).embedder_fields_count_ =
                (*(*this).embedder_fields_count_).wrapping_add(field_stats.embedded_fields_count_() as usize);
            // Smi fields are also included into pointer words.
            tagged_fields_count_in_object =
                tagged_fields_count_in_object.wrapping_sub(field_stats.smi_fields_count_() as usize);
            *(*this).tagged_fields_count_ =
                (*(*this).tagged_fields_count_).wrapping_sub(field_stats.smi_fields_count_() as usize);
            *(*this).inobject_smi_fields_count_ =
                (*(*this).inobject_smi_fields_count_).wrapping_add(field_stats.smi_fields_count_() as usize);
        } else if IsHeapNumber_Tagged_HeapObject(host) {
            raw_fields_count_in_object = raw_fields_count_in_object.wrapping_sub((kDoubleSize / kTaggedSize) as usize);
            *(*this).boxed_double_fields_count_ = (*(*this).boxed_double_fields_count_).wrapping_add(1);
        } else if IsSeqString_Tagged_HeapObject(host) {
            let string_data = (String_::length_AcquireLoadTag(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SeqString>(
                    host,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const String_,
                kAcquireLoad,
            )
            .wrapping_mul(if String_::IsOneByteRepresentation(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                    host,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                1i32
            } else {
                2i32
            } as u32)
                / kTaggedSize as u32) as i32;
            raw_fields_count_in_object = raw_fields_count_in_object.wrapping_sub(string_data as usize);
            *(*this).string_data_count_ = (*(*this).string_data_count_).wrapping_add(string_data as usize);
        }
        *(*this).raw_fields_count_ = (*(*this).raw_fields_count_).wrapping_add(raw_fields_count_in_object);
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        *(*this).tagged_fields_count_ = (*(*this).tagged_fields_count_)
            .wrapping_add(end.base.op_sub_T::<{ internal_kSlotDataSize_4d82c }>(start.base));
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        *(*this).tagged_fields_count_ = (*(*this).tagged_fields_count_)
            .wrapping_add(end.base.op_sub_T::<{ internal_kSlotDataSize_4d82c }>(start.base));
    }

    #[inline(always)]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        *(*this).tagged_fields_count_ = (*(*this).tagged_fields_count_).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        // InstructionStream target is most likely encoded as a relative 32-bit
        // offset and not as a full tagged value, so there's nothing to count.
    }

    #[inline]
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        *(*this).tagged_fields_count_ = (*(*this).tagged_fields_count_).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        // Just do nothing, but avoid the inherited UNREACHABLE implementation.
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FieldStatsCollector_JSObjectFieldStats {
    pub bits: [u8; 3],
}

impl FieldStatsCollector_JSObjectFieldStats {
    #[inline(always)]
    pub unsafe fn embedded_fields_count_(&self) -> u32 {
        rt::bits_get_wide((&raw const self.bits).cast(), 0, 10) as u32
    }

    #[inline(always)]
    pub unsafe fn set_embedded_fields_count_(&mut self, value: u32) {
        rt::bits_set_wide((&raw mut self.bits).cast(), 0, 10, value as u64)
    }

    #[inline(always)]
    pub unsafe fn smi_fields_count_(&self) -> u32 { rt::bits_get_wide((&raw const self.bits).cast(), 10, 10) as u32 }

    #[inline(always)]
    pub unsafe fn set_smi_fields_count_(&mut self, value: u32) {
        rt::bits_set_wide((&raw mut self.bits).cast(), 10, 10, value as u64)
    }
}

impl FieldStatsCollector_JSObjectFieldStats {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: [0; 3] } }
}

impl FieldStatsCollector {
    pub unsafe fn GetInobjectFieldStats(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
    ) -> FieldStatsCollector_JSObjectFieldStats {
        let iter =
            unordered_map_Tagged_Map_b899::find_Tagged_Map_ref(&raw mut (*this).field_stats_cache_, &raw const map);
        if !__Cr_op_eq_T_T_95895::<internal_Tagged_c3d49<Map>, FieldStatsCollector_JSObjectFieldStats>(
            iter,
            unordered_map_Tagged_Map_b899::end(&raw mut (*this).field_stats_cache_),
        ) {
            return (*iter.op_arrow()).second;
        }
        // Iterate descriptor array and calculate stats.
        let mut stats = FieldStatsCollector_JSObjectFieldStats::new();
        stats.set_embedded_fields_count_(JSObject::GetEmbedderFieldCount_Tagged_Map(map) as u32);
        if !Map::is_dictionary_map(map.op_arrow()) {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow());
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                let descriptor = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor);
                if details.location() == property_location::kField {
                    let index = FieldIndex::ForDetails(map, details);
                    // Stop on first out-of-object field.
                    if !index.is_inobject() {
                        break;
                    }
                    if details.representation().IsSmi() {
                        stats.set_smi_fields_count_(stats.smi_fields_count_().wrapping_add(1));
                    }
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
        unordered_map_Tagged_Map_b899::insert_8e18(
            &raw mut (*this).field_stats_cache_,
            &mut __Cr_make_pair_T_T_525_9be21::<internal_Tagged_c3d49<Map>, FieldStatsCollector_JSObjectFieldStats>(
                map, stats,
            ),
        );
        stats
    }
}

impl ObjectStats {
    pub unsafe fn ClearObjectStats(this: *mut Self, clear_last_time_stats: bool) {
        rt::memset_inline(
            &raw mut (*this).object_counts_ as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).object_sizes_ as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).over_allocated_ as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).size_histogram_ as *mut rt::c_void,
            0i32,
            size_of::<[[usize; Self::kNumberOfBuckets as usize]; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).over_allocated_histogram_ as *mut rt::c_void,
            0i32,
            size_of::<[[usize; Self::kNumberOfBuckets as usize]; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        if clear_last_time_stats {
            rt::memset_inline(
                &raw mut (*this).object_counts_last_time_ as *mut rt::c_void,
                0i32,
                size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
            );
            rt::memset_inline(
                &raw mut (*this).object_sizes_last_time_ as *mut rt::c_void,
                0i32,
                size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
            );
        }
        (*this).tagged_fields_count_ = 0;
        (*this).embedder_fields_count_ = 0;
        (*this).inobject_smi_fields_count_ = 0;
        (*this).boxed_double_fields_count_ = 0;
        (*this).string_data_count_ = 0;
        (*this).raw_fields_count_ = 0;
        vector_ObjectData::__Cr_clear_b473f(&raw mut (*this).objects_main_);
        vector_ObjectData::__Cr_clear_b473f(&raw mut (*this).objects_trusted_);
        vector_ObjectData::__Cr_clear_b473f(&raw mut (*this).objects_code_);
    }
}

/// Tell the compiler to never inline this: occasionally, the optimizer will
/// decide to inline this and unroll the loop, making the compiled code more than
/// 100KB larger.
#[inline(never)]
pub unsafe fn PrintJSONArray(array: *mut usize, len: i32) {
    PrintF(c"[ ".as_ptr(), rt::va!());
    for i in 0..len {
        PrintF(c"%zu".as_ptr(), rt::va!(*array.offset(i as isize)));
        if i != len - 1 {
            PrintF(c", ".as_ptr(), rt::va!());
        }
    }
    PrintF(c" ]".as_ptr(), rt::va!());
}

#[inline(never)]
pub unsafe fn DumpJSONArray(stream: *mut stringstream, array: *mut usize, len: i32) {
    op_shl_usize_ptr(
        (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        &internal_PrintCollection_T_186_9badd::<usize>(base_Vector_02473::<usize>::new_T_usize(array, len as usize)),
    );
}

impl ObjectStats {
    pub unsafe fn PrintKeyAndId(this: *mut Self, key: *const i8, mut gc_count: StrongAlias<GCEpochTag, u32>) {
        PrintF(
            c"\"isolate\": \"%p\", \"id\": %d, \"key\": \"%s\", ".as_ptr(),
            rt::va!(
                Self::isolate(this) as *mut rt::c_void,
                *StrongAlias::<GCEpochTag, u32>::base_value_bcff7(&raw mut gc_count),
                key
            ),
        );
    }

    /// The following functions are excluded from inline to reduce the overall
    /// binary size of VB. On x64 this save around 80KB.
    #[inline(never)]
    pub unsafe fn PrintInstanceTypeJSON(
        this: *mut Self,
        key: *const i8,
        gc_count: StrongAlias<GCEpochTag, u32>,
        name: *const i8,
        index: i32,
    ) {
        PrintF(c"{ ".as_ptr(), rt::va!());
        Self::PrintKeyAndId(this, key, gc_count);
        PrintF(c"\"type\": \"instance_type_data\", ".as_ptr(), rt::va!());
        PrintF(c"\"instance_type\": %d, ".as_ptr(), rt::va!(index));
        PrintF(c"\"instance_type_name\": \"%s\", ".as_ptr(), rt::va!(name));
        PrintF(
            c"\"overall\": %zu, ".as_ptr(),
            rt::va!(*(&raw mut (*this).object_sizes_ as *mut usize).offset(index as isize)),
        );
        PrintF(
            c"\"count\": %zu, ".as_ptr(),
            rt::va!(*(&raw mut (*this).object_counts_ as *mut usize).offset(index as isize)),
        );
        PrintF(
            c"\"over_allocated\": %zu, ".as_ptr(),
            rt::va!(*(&raw mut (*this).over_allocated_ as *mut usize).offset(index as isize)),
        );
        PrintF(c"\"histogram\": ".as_ptr(), rt::va!());
        PrintJSONArray(
            (&raw mut (*this).size_histogram_ as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::kNumberOfBuckets,
        );
        PrintF(c",".as_ptr(), rt::va!());
        PrintF(c"\"over_allocated_histogram\": ".as_ptr(), rt::va!());
        PrintJSONArray(
            (&raw mut (*this).over_allocated_histogram_ as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::kNumberOfBuckets,
        );
        PrintF(c" }\n".as_ptr(), rt::va!());
    }

    pub unsafe fn PrintJSON(this: *mut Self, mut key: *const i8) {
        let time = Isolate::time_millis_since_init(Self::isolate(this));
        let mut gc_count = Heap::gc_count(Self::heap(this));
        // gc_descriptor
        PrintF(c"{ ".as_ptr(), rt::va!());
        Self::PrintKeyAndId(this, key, gc_count);
        PrintF(c"\"type\": \"gc_descriptor\", \"time\": %f }\n".as_ptr(), rt::va!(time));
        // field_data
        PrintF(c"{ ".as_ptr(), rt::va!());
        Self::PrintKeyAndId(this, key, gc_count);
        PrintF(c"\"type\": \"field_data\"".as_ptr(), rt::va!());
        PrintF(
            c", \"tagged_fields\": %zu".as_ptr(),
            rt::va!((*this).tagged_fields_count_.wrapping_mul(kTaggedSize as usize)),
        );
        PrintF(
            c", \"embedder_fields\": %zu".as_ptr(),
            rt::va!((*this).embedder_fields_count_.wrapping_mul(kEmbedderDataSlotSize as usize)),
        );
        PrintF(
            c", \"inobject_smi_fields\": %zu".as_ptr(),
            rt::va!((*this).inobject_smi_fields_count_.wrapping_mul(kTaggedSize as usize)),
        );
        PrintF(
            c", \"boxed_double_fields\": %zu".as_ptr(),
            rt::va!((*this).boxed_double_fields_count_.wrapping_mul(kDoubleSize as usize)),
        );
        PrintF(
            c", \"string_data\": %zu".as_ptr(),
            rt::va!((*this).string_data_count_.wrapping_mul(kTaggedSize as usize)),
        );
        PrintF(
            c", \"other_raw_fields\": %zu".as_ptr(),
            rt::va!((*this).raw_fields_count_.wrapping_mul(kSystemPointerSize as usize)),
        );
        PrintF(c" }\n".as_ptr(), rt::va!());
        // bucket_sizes
        PrintF(c"{ ".as_ptr(), rt::va!());
        Self::PrintKeyAndId(this, key, gc_count);
        PrintF(c"\"type\": \"bucket_sizes\", \"sizes\": [ ".as_ptr(), rt::va!());
        for i in 0..Self::kNumberOfBuckets {
            PrintF(c"%d".as_ptr(), rt::va!(1i32 << (Self::kFirstBucketShift + i)));
            if i != Self::kNumberOfBuckets - 1 {
                PrintF(c", ".as_ptr(), rt::va!());
            }
        }
        PrintF(c" ] }\n".as_ptr(), rt::va!());
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"SYMBOL_TYPE".as_ptr(), instance_types::SYMBOL_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BIG_INT_BASE_TYPE".as_ptr(),
            instance_types::BIG_INT_BASE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::HEAP_NUMBER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"ODDBALL_TYPE".as_ptr(), instance_types::ODDBALL_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CALLABLE_TASK_TYPE".as_ptr(),
            instance_types::CALLABLE_TASK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CALLBACK_TASK_TYPE".as_ptr(),
            instance_types::CALLBACK_TASK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"LOAD_HANDLER_TYPE".as_ptr(),
            instance_types::LOAD_HANDLER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"STORE_HANDLER_TYPE".as_ptr(),
            instance_types::STORE_HANDLER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
            instance_types::ACCESS_CHECK_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ACCESSOR_PAIR_TYPE".as_ptr(),
            instance_types::ACCESSOR_PAIR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BREAK_POINT_TYPE".as_ptr(),
            instance_types::BREAK_POINT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BREAK_POINT_INFO_TYPE".as_ptr(),
            instance_types::BREAK_POINT_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BYTECODE_WRAPPER_TYPE".as_ptr(),
            instance_types::BYTECODE_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CALL_SITE_INFO_TYPE".as_ptr(),
            instance_types::CALL_SITE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CLASS_BOILERPLATE_TYPE".as_ptr(),
            instance_types::CLASS_BOILERPLATE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CLASS_POSITIONS_TYPE".as_ptr(),
            instance_types::CLASS_POSITIONS_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CODE_WRAPPER_TYPE".as_ptr(),
            instance_types::CODE_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ENUM_CACHE_TYPE".as_ptr(),
            instance_types::ENUM_CACHE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ERROR_STACK_DATA_TYPE".as_ptr(),
            instance_types::ERROR_STACK_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_CELL_TYPE".as_ptr(),
            instance_types::FEEDBACK_CELL_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MODULE_REQUEST_TYPE".as_ptr(),
            instance_types::MODULE_REQUEST_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROMISE_CAPABILITY_TYPE".as_ptr(),
            instance_types::PROMISE_CAPABILITY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROMISE_REACTION_TYPE".as_ptr(),
            instance_types::PROMISE_REACTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTOTYPE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"SCRIPT_TYPE".as_ptr(), instance_types::SCRIPT_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
            instance_types::SCRIPT_OR_MODULE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"STACK_FRAME_INFO_TYPE".as_ptr(),
            instance_types::STACK_FRAME_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"STACK_TRACE_INFO_TYPE".as_ptr(),
            instance_types::STACK_TRACE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"TUPLE2_TYPE".as_ptr(), instance_types::TUPLE2_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_TAG_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::ATOM_REG_EXP_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"IR_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::IR_REG_EXP_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_FUNCTION_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BYTECODE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTECODE_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"CODE_TYPE".as_ptr(), instance_types::CODE_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DEBUG_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INTERPRETER_DATA_TYPE".as_ptr(),
            instance_types::INTERPRETER_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INSTRUCTION_STREAM_TYPE".as_ptr(),
            instance_types::INSTRUCTION_STREAM_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TRUSTED_FOREIGN_TYPE".as_ptr(),
            instance_types::TRUSTED_FOREIGN_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_IMPORT_DATA_TYPE".as_ptr(),
            instance_types::WASM_IMPORT_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"MAP_TYPE".as_ptr(), instance_types::MAP_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"FOREIGN_TYPE".as_ptr(), instance_types::FOREIGN_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"HASH_TABLE_TYPE".as_ptr(),
            instance_types::HASH_TABLE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
            instance_types::GLOBAL_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::NAME_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_SET_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TRANSITION_ARRAY_TYPE".as_ptr(),
            instance_types::TRANSITION_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTE_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
            instance_types::REG_EXP_MATCH_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"AWAIT_CONTEXT_TYPE".as_ptr(),
            instance_types::AWAIT_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            instance_types::BLOCK_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CATCH_CONTEXT_TYPE".as_ptr(),
            instance_types::CATCH_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EVAL_CONTEXT_TYPE".as_ptr(),
            instance_types::EVAL_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FUNCTION_CONTEXT_TYPE".as_ptr(),
            instance_types::FUNCTION_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MODULE_CONTEXT_TYPE".as_ptr(),
            instance_types::MODULE_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            instance_types::NATIVE_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_CONTEXT_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WITH_CONTEXT_TYPE".as_ptr(),
            instance_types::WITH_CONTEXT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SYNTHETIC_MODULE_TYPE".as_ptr(),
            instance_types::SYNTHETIC_MODULE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ACCESSOR_INFO_TYPE".as_ptr(),
            instance_types::ACCESSOR_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ALLOCATION_SITE_TYPE".as_ptr(),
            instance_types::ALLOCATION_SITE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ARRAY_LIST_TYPE".as_ptr(),
            instance_types::ARRAY_LIST_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"CELL_TYPE".as_ptr(), instance_types::CELL_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CONTEXT_CELL_TYPE".as_ptr(),
            instance_types::CONTEXT_CELL_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"COVERAGE_INFO_TYPE".as_ptr(),
            instance_types::COVERAGE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
            instance_types::CPP_GCMANAGED_BASE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            instance_types::DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
            instance_types::DOUBLE_STRING_CACHE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_METADATA_TYPE".as_ptr(),
            instance_types::FEEDBACK_METADATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_TYPE".as_ptr(),
            instance_types::FEEDBACK_VECTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"FILLER_TYPE".as_ptr(), instance_types::FILLER_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FREE_SPACE_TYPE".as_ptr(),
            instance_types::FREE_SPACE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
            instance_types::HASH_SEED_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"HOLE_TYPE".as_ptr(), instance_types::HOLE_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INTERCEPTOR_INFO_TYPE".as_ptr(),
            instance_types::INTERCEPTOR_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
            instance_types::MEGA_DOM_HANDLER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::PREPARSE_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROPERTY_ARRAY_TYPE".as_ptr(),
            instance_types::PROPERTY_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROPERTY_CELL_TYPE".as_ptr(),
            instance_types::PROPERTY_CELL_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCOPE_INFO_TYPE".as_ptr(),
            instance_types::SCOPE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SORT_STATE_TYPE".as_ptr(),
            instance_types::SORT_STATE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_FUNC_REF_TYPE".as_ptr(),
            instance_types::WASM_FUNC_REF_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_NULL_TYPE".as_ptr(),
            instance_types::WASM_NULL_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_RESUME_DATA_TYPE".as_ptr(),
            instance_types::WASM_RESUME_DATA_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_STACK_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_STACK_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_TYPE_INFO_TYPE".as_ptr(),
            instance_types::WASM_TYPE_INFO_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
            instance_types::WEAK_ARRAY_LIST_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WEAK_CELL_TYPE".as_ptr(),
            instance_types::WEAK_CELL_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_ARRAY_TYPE".as_ptr(),
            instance_types::WASM_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_STRUCT_TYPE".as_ptr(),
            instance_types::WASM_STRUCT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_PROXY_TYPE".as_ptr(),
            instance_types::JS_PROXY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_OBJECT_TYPE".as_ptr(),
            instance_types::JS_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_PROXY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_API_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"JS_MAP_TYPE".as_ptr(), instance_types::JS_MAP_TYPE as i32);
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"JS_SET_TYPE".as_ptr(), instance_types::JS_SET_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_PROMISE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_WEAK_MAP_TYPE".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_WEAK_SET_TYPE".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARRAY_TYPE".as_ptr(),
            instance_types::JS_ARRAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_COLLATOR_TYPE".as_ptr(),
            instance_types::JS_COLLATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(this, key, gc_count, c"JS_DATE_TYPE".as_ptr(), instance_types::JS_DATE_TYPE as i32);
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_DURATION_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ERROR_TYPE".as_ptr(),
            instance_types::JS_ERROR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_LIST_FORMAT_TYPE".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_LOCALE_TYPE".as_ptr(),
            instance_types::JS_LOCALE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
            instance_types::JS_MESSAGE_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_PLURAL_RULES_TYPE".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_RAW_JSON_TYPE".as_ptr(),
            instance_types::JS_RAW_JSON_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SEGMENTER_TYPE".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SEGMENTS_TYPE".as_ptr(),
            instance_types::JS_SEGMENTS_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_SHADOW_REALM_TYPE".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_DURATION_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_WEAK_REF_TYPE".as_ptr(),
            instance_types::JS_WEAK_REF_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MEMORY_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MODULE_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TABLE_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_TAG_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TAG_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_VALUE_OBJECT_TYPE as i32,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BYTECODE_HANDLER".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BYTECODE_HANDLER,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FOR_TESTING".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FOR_TESTING,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FOR_TESTING_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FOR_TESTING_JS,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BUILTIN".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BUILTIN,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REGEXP".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::REGEXP,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_FUNCTION,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_TO_CAPI_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_TO_CAPI_FUNCTION,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_TO_JS_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_TO_JS_FUNCTION,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_TO_WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_TO_WASM_FUNCTION,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"C_WASM_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::C_WASM_ENTRY,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"INTERPRETED_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::INTERPRETED_FUNCTION,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BASELINE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BASELINE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAGLEV".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAGLEV,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"TURBOFAN_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::TURBOFAN_JS,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASM_STACK_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_STACK_ENTRY,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ARRAY_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ARRAY_DICTIONARY_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ARRAY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ARRAY_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BOILERPLATE_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BOILERPLATE_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BOILERPLATE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BOILERPLATE_PROPERTY_ARRAY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BOILERPLATE_PROPERTY_DICTIONARY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BYTECODE_ARRAY_CONSTANT_POOL_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BYTECODE_ARRAY_HANDLER_TABLE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"COW_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::COW_ARRAY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DEOPTIMIZATION_DATA_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::DEOPTIMIZATION_DATA_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DEPENDENT_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::DEPENDENT_CODE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::DEPRECATED_DESCRIPTOR_ARRAY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"EMBEDDED_OBJECT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::EMBEDDED_OBJECT_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ENUM_KEYS_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ENUM_KEYS_CACHE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"ENUM_INDICES_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ENUM_INDICES_CACHE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_ENTRY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_ENTRY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_HEADER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_HEADER_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_CALL_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_ENUM_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_LOAD_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_OTHER_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_STORE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"GLOBAL_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::GLOBAL_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"GLOBAL_PROPERTIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::GLOBAL_PROPERTIES_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_ARRAY_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_ARRAY_BOILERPLATE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_COLLECTION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_COLLECTION_TABLE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_OBJECT_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_OBJECT_BOILERPLATE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"JS_UNCOMPILED_FUNCTION_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_UNCOMPILED_FUNCTION_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAP_ABANDONED_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_ABANDONED_PROTOTYPE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAP_DEPRECATED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_DEPRECATED_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAP_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_DICTIONARY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAP_PROTOTYPE_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_PROTOTYPE_DICTIONARY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAP_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_PROTOTYPE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"MAP_STABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_STABLE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"NUMBER_STRING_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::NUMBER_STRING_CACHE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_DICTIONARY_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_ELEMENTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_PROPERTY_ARRAY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_PROPERTY_DICTIONARY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_TO_CODE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OPTIMIZED_CODE_LITERALS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OPTIMIZED_CODE_LITERALS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"OTHER_CONTEXT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OTHER_CONTEXT_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTOTYPE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_PROPERTY_ARRAY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_PROPERTY_DICTIONARY_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"PROTOTYPE_USERS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_USERS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"REGEXP_MULTIPLE_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::REGEXP_MULTIPLE_CACHE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"RELOC_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::RELOC_INFO_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"RETAINED_MAPS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::RETAINED_MAPS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_LIST_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_LIST_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_INFOS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_INFOS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SERIALIZED_OBJECTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SERIALIZED_OBJECTS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"STRING_SPLIT_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::STRING_SPLIT_CACHE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"SOURCE_POSITION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SOURCE_POSITION_TABLE_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE,
        );
        Self::PrintInstanceTypeJSON(
            this,
            key,
            gc_count,
            c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE,
        );
        if (*v8_flags.p()).trace_gc_object_stats_all_objects.to_bool() {
            let print_objects =
                ObjectStats_PrintJSON_Lambda { this_: this, key: &raw mut key, gc_count: &raw mut gc_count };
            ObjectStats_PrintJSON_Lambda::call_vector_ObjectData(
                &raw const print_objects,
                c"main".as_ptr(),
                &raw mut (*this).objects_main_,
            );
            ObjectStats_PrintJSON_Lambda::call_vector_ObjectData(
                &raw const print_objects,
                c"trusted".as_ptr(),
                &raw mut (*this).objects_trusted_,
            );
            ObjectStats_PrintJSON_Lambda::call_vector_ObjectData(
                &raw const print_objects,
                c"code".as_ptr(),
                &raw mut (*this).objects_code_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats_PrintJSON_Lambda {
    pub this_: *mut ObjectStats,
    pub key: *mut *const i8,
    pub gc_count: *mut StrongAlias<GCEpochTag, u32>,
}

impl ObjectStats_PrintJSON_Lambda {
    #[inline]
    pub unsafe fn call_vector_ObjectData(this: *const Self, cage: *const i8, objects: *mut vector_ObjectData) {
        sort_0af5(
            vector_ObjectData::begin(objects),
            vector_ObjectData::end(objects),
            ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda { _empty: 0 },
        );
        PrintF(c"{ ".as_ptr(), rt::va!());
        ObjectStats::PrintKeyAndId((*this).this_, *(*this).key, *(*this).gc_count);
        PrintF(c"\"type\": \"objects\", \"cage\": \"%s\", \"data\": [".as_ptr(), rt::va!(cage));
        let mut first = true;
        let mut prev_address: u32 = 0;
        for data in rt::each(vector_ObjectData::begin(objects).__i_, vector_ObjectData::end(objects).__i_) {
            if (*data).address == prev_address {
                continue;
            }
            if !first {
                PrintF(c",".as_ptr(), rt::va!());
            }
            PrintF(c"[%u, %zu, %d]".as_ptr(), rt::va!((*data).address, (*data).size, (*data).type_));
            prev_address = (*data).address;
            first = false;
        }
        PrintF(c"] }\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda {
    pub _empty: u8,
}

impl ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const ObjectStats_ObjectData, b: *const ObjectStats_ObjectData) -> bool {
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

impl ObjectStats {
    #[inline(never)]
    pub unsafe fn DumpInstanceTypeData(this: *mut Self, stream: *mut stringstream, name: *const i8, index: i32) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"".as_ptr(),
                ),
                name,
            ),
            c"\":{".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"type\":".as_ptr(),
                ),
                index,
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"overall\":".as_ptr(),
                ),
                *(&raw mut (*this).object_sizes_ as *mut usize).offset(index as isize),
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"count\":".as_ptr(),
                ),
                *(&raw mut (*this).object_counts_ as *mut usize).offset(index as isize),
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"over_allocated\":".as_ptr(),
                ),
                *(&raw mut (*this).over_allocated_ as *mut usize).offset(index as isize),
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"\"histogram\":".as_ptr(),
        );
        DumpJSONArray(
            stream,
            (&raw mut (*this).size_histogram_ as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::kNumberOfBuckets,
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c",\"over_allocated_histogram\":".as_ptr(),
        );
        DumpJSONArray(
            stream,
            (&raw mut (*this).over_allocated_histogram_ as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::kNumberOfBuckets,
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"},".as_ptr(),
        );
    }

    pub unsafe fn Dump(this: *mut Self, stream: *mut stringstream) {
        let time = Isolate::time_millis_since_init(Self::isolate(this));
        let gc_count = Heap::gc_count(Self::heap(this));
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"{".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"isolate\":\"".as_ptr(),
                ),
                Self::isolate(this) as *const rt::c_void,
            ),
            c"\",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl::<GCEpochTag>(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"id\":".as_ptr(),
                ),
                &raw const gc_count,
            ),
            c",".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_f64(
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"time\":".as_ptr(),
                ),
                time,
            ),
            c",".as_ptr(),
        );
        // field_data
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"\"field_data\":{".as_ptr(),
        );
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\"tagged_fields\":".as_ptr(),
            ),
            (*this).tagged_fields_count_.wrapping_mul(kTaggedSize as usize),
        );
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",\"embedder_fields\":".as_ptr(),
            ),
            (*this).embedder_fields_count_.wrapping_mul(kEmbedderDataSlotSize as usize),
        );
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",\"inobject_smi_fields\": ".as_ptr(),
            ),
            (*this).inobject_smi_fields_count_.wrapping_mul(kTaggedSize as usize),
        );
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",\"boxed_double_fields\": ".as_ptr(),
            ),
            (*this).boxed_double_fields_count_.wrapping_mul(kDoubleSize as usize),
        );
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",\"string_data\": ".as_ptr(),
            ),
            (*this).string_data_count_.wrapping_mul(kTaggedSize as usize),
        );
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",\"other_raw_fields\":".as_ptr(),
            ),
            (*this).raw_fields_count_.wrapping_mul(kSystemPointerSize as usize),
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"}, ".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"\"bucket_sizes\":[".as_ptr(),
        );
        for i in 0..Self::kNumberOfBuckets {
            ostream::op_shl_i32(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                1 << (Self::kFirstBucketShift + i),
            );
            if i != Self::kNumberOfBuckets - 1 {
                op_shl_char_traits_i8_i8_ptr(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c",".as_ptr(),
                );
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"],".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"\"type_data\":{".as_ptr(),
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"SYMBOL_TYPE".as_ptr(), instance_types::SYMBOL_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BIG_INT_BASE_TYPE".as_ptr(),
            instance_types::BIG_INT_BASE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"HEAP_NUMBER_TYPE".as_ptr(), instance_types::HEAP_NUMBER_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"ODDBALL_TYPE".as_ptr(), instance_types::ODDBALL_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CALLABLE_TASK_TYPE".as_ptr(),
            instance_types::CALLABLE_TASK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CALLBACK_TASK_TYPE".as_ptr(),
            instance_types::CALLBACK_TASK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"LOAD_HANDLER_TYPE".as_ptr(),
            instance_types::LOAD_HANDLER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"STORE_HANDLER_TYPE".as_ptr(),
            instance_types::STORE_HANDLER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
            instance_types::ACCESS_CHECK_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ACCESSOR_PAIR_TYPE".as_ptr(),
            instance_types::ACCESSOR_PAIR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"BREAK_POINT_TYPE".as_ptr(), instance_types::BREAK_POINT_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BREAK_POINT_INFO_TYPE".as_ptr(),
            instance_types::BREAK_POINT_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BYTECODE_WRAPPER_TYPE".as_ptr(),
            instance_types::BYTECODE_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CALL_SITE_INFO_TYPE".as_ptr(),
            instance_types::CALL_SITE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CLASS_BOILERPLATE_TYPE".as_ptr(),
            instance_types::CLASS_BOILERPLATE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CLASS_POSITIONS_TYPE".as_ptr(),
            instance_types::CLASS_POSITIONS_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CODE_WRAPPER_TYPE".as_ptr(),
            instance_types::CODE_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"ENUM_CACHE_TYPE".as_ptr(), instance_types::ENUM_CACHE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ERROR_STACK_DATA_TYPE".as_ptr(),
            instance_types::ERROR_STACK_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_CELL_TYPE".as_ptr(),
            instance_types::FEEDBACK_CELL_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MODULE_REQUEST_TYPE".as_ptr(),
            instance_types::MODULE_REQUEST_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROMISE_CAPABILITY_TYPE".as_ptr(),
            instance_types::PROMISE_CAPABILITY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROMISE_REACTION_TYPE".as_ptr(),
            instance_types::PROMISE_REACTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTOTYPE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"SCRIPT_TYPE".as_ptr(), instance_types::SCRIPT_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
            instance_types::SCRIPT_OR_MODULE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"STACK_FRAME_INFO_TYPE".as_ptr(),
            instance_types::STACK_FRAME_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"STACK_TRACE_INFO_TYPE".as_ptr(),
            instance_types::STACK_TRACE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"TUPLE2_TYPE".as_ptr(), instance_types::TUPLE2_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_TAG_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::ATOM_REG_EXP_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"IR_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::IR_REG_EXP_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_FUNCTION_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BYTECODE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTECODE_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"CODE_TYPE".as_ptr(), instance_types::CODE_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"DEBUG_INFO_TYPE".as_ptr(), instance_types::DEBUG_INFO_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INTERPRETER_DATA_TYPE".as_ptr(),
            instance_types::INTERPRETER_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INSTRUCTION_STREAM_TYPE".as_ptr(),
            instance_types::INSTRUCTION_STREAM_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TRUSTED_FOREIGN_TYPE".as_ptr(),
            instance_types::TRUSTED_FOREIGN_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_IMPORT_DATA_TYPE".as_ptr(),
            instance_types::WASM_IMPORT_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"MAP_TYPE".as_ptr(), instance_types::MAP_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"FOREIGN_TYPE".as_ptr(), instance_types::FOREIGN_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"FIXED_ARRAY_TYPE".as_ptr(), instance_types::FIXED_ARRAY_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"HASH_TABLE_TYPE".as_ptr(), instance_types::HASH_TABLE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
            instance_types::GLOBAL_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::NAME_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_SET_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TRANSITION_ARRAY_TYPE".as_ptr(),
            instance_types::TRANSITION_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"BYTE_ARRAY_TYPE".as_ptr(), instance_types::BYTE_ARRAY_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
            instance_types::REG_EXP_MATCH_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"AWAIT_CONTEXT_TYPE".as_ptr(),
            instance_types::AWAIT_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            instance_types::BLOCK_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CATCH_CONTEXT_TYPE".as_ptr(),
            instance_types::CATCH_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EVAL_CONTEXT_TYPE".as_ptr(),
            instance_types::EVAL_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FUNCTION_CONTEXT_TYPE".as_ptr(),
            instance_types::FUNCTION_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MODULE_CONTEXT_TYPE".as_ptr(),
            instance_types::MODULE_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            instance_types::NATIVE_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_CONTEXT_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WITH_CONTEXT_TYPE".as_ptr(),
            instance_types::WITH_CONTEXT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SYNTHETIC_MODULE_TYPE".as_ptr(),
            instance_types::SYNTHETIC_MODULE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ACCESSOR_INFO_TYPE".as_ptr(),
            instance_types::ACCESSOR_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ALLOCATION_SITE_TYPE".as_ptr(),
            instance_types::ALLOCATION_SITE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"ARRAY_LIST_TYPE".as_ptr(), instance_types::ARRAY_LIST_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"CELL_TYPE".as_ptr(), instance_types::CELL_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CONTEXT_CELL_TYPE".as_ptr(),
            instance_types::CONTEXT_CELL_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"COVERAGE_INFO_TYPE".as_ptr(),
            instance_types::COVERAGE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
            instance_types::CPP_GCMANAGED_BASE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            instance_types::DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
            instance_types::DOUBLE_STRING_CACHE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_METADATA_TYPE".as_ptr(),
            instance_types::FEEDBACK_METADATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_TYPE".as_ptr(),
            instance_types::FEEDBACK_VECTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"FILLER_TYPE".as_ptr(), instance_types::FILLER_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"FREE_SPACE_TYPE".as_ptr(), instance_types::FREE_SPACE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
            instance_types::HASH_SEED_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"HOLE_TYPE".as_ptr(), instance_types::HOLE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INTERCEPTOR_INFO_TYPE".as_ptr(),
            instance_types::INTERCEPTOR_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
            instance_types::MEGA_DOM_HANDLER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::PREPARSE_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROPERTY_ARRAY_TYPE".as_ptr(),
            instance_types::PROPERTY_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROPERTY_CELL_TYPE".as_ptr(),
            instance_types::PROPERTY_CELL_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"SCOPE_INFO_TYPE".as_ptr(), instance_types::SCOPE_INFO_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"SORT_STATE_TYPE".as_ptr(), instance_types::SORT_STATE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_FUNC_REF_TYPE".as_ptr(),
            instance_types::WASM_FUNC_REF_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"WASM_NULL_TYPE".as_ptr(), instance_types::WASM_NULL_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_RESUME_DATA_TYPE".as_ptr(),
            instance_types::WASM_RESUME_DATA_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_STACK_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_STACK_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_TYPE_INFO_TYPE".as_ptr(),
            instance_types::WASM_TYPE_INFO_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
            instance_types::WEAK_ARRAY_LIST_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"WEAK_CELL_TYPE".as_ptr(), instance_types::WEAK_CELL_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"WASM_ARRAY_TYPE".as_ptr(), instance_types::WASM_ARRAY_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"WASM_STRUCT_TYPE".as_ptr(), instance_types::WASM_STRUCT_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"JS_PROXY_TYPE".as_ptr(), instance_types::JS_PROXY_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"JS_OBJECT_TYPE".as_ptr(), instance_types::JS_OBJECT_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_PROXY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_API_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_MAP_TYPE".as_ptr(), instance_types::JS_MAP_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"JS_SET_TYPE".as_ptr(), instance_types::JS_SET_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_PROMISE_TYPE".as_ptr(), instance_types::JS_PROMISE_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"JS_WEAK_MAP_TYPE".as_ptr(), instance_types::JS_WEAK_MAP_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"JS_WEAK_SET_TYPE".as_ptr(), instance_types::JS_WEAK_SET_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_ARRAY_TYPE".as_ptr(), instance_types::JS_ARRAY_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_COLLATOR_TYPE".as_ptr(), instance_types::JS_COLLATOR_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_DATE_TYPE".as_ptr(), instance_types::JS_DATE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_DURATION_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_ERROR_TYPE".as_ptr(), instance_types::JS_ERROR_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_LIST_FORMAT_TYPE".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_LOCALE_TYPE".as_ptr(), instance_types::JS_LOCALE_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
            instance_types::JS_MESSAGE_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_PLURAL_RULES_TYPE".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_RAW_JSON_TYPE".as_ptr(), instance_types::JS_RAW_JSON_TYPE as i32);
        Self::DumpInstanceTypeData(this, stream, c"JS_REG_EXP_TYPE".as_ptr(), instance_types::JS_REG_EXP_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SEGMENTER_TYPE".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_SEGMENTS_TYPE".as_ptr(), instance_types::JS_SEGMENTS_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_SHADOW_REALM_TYPE".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_DURATION_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(this, stream, c"JS_WEAK_REF_TYPE".as_ptr(), instance_types::JS_WEAK_REF_TYPE as i32);
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MEMORY_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MODULE_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TABLE_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_TAG_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TAG_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_VALUE_OBJECT_TYPE as i32,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BYTECODE_HANDLER".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BYTECODE_HANDLER,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FOR_TESTING".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FOR_TESTING,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FOR_TESTING_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FOR_TESTING_JS,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BUILTIN".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BUILTIN,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REGEXP".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::REGEXP,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_FUNCTION,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_TO_CAPI_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_TO_CAPI_FUNCTION,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_TO_JS_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_TO_JS_FUNCTION,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_TO_WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_TO_WASM_FUNCTION,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"C_WASM_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::C_WASM_ENTRY,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"INTERPRETED_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::INTERPRETED_FUNCTION,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BASELINE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BASELINE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAGLEV".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAGLEV,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"TURBOFAN_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::TURBOFAN_JS,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASM_STACK_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASM_STACK_ENTRY,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ARRAY_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ARRAY_DICTIONARY_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ARRAY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ARRAY_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BOILERPLATE_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BOILERPLATE_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BOILERPLATE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BOILERPLATE_PROPERTY_ARRAY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BOILERPLATE_PROPERTY_DICTIONARY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BYTECODE_ARRAY_CONSTANT_POOL_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::BYTECODE_ARRAY_HANDLER_TABLE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"COW_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::COW_ARRAY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DEOPTIMIZATION_DATA_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::DEOPTIMIZATION_DATA_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DEPENDENT_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::DEPENDENT_CODE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::DEPRECATED_DESCRIPTOR_ARRAY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"EMBEDDED_OBJECT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::EMBEDDED_OBJECT_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ENUM_KEYS_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ENUM_KEYS_CACHE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"ENUM_INDICES_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::ENUM_INDICES_CACHE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_ENTRY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_ENTRY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_HEADER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_HEADER_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_CALL_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_ENUM_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_LOAD_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_OTHER_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_STORE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"GLOBAL_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::GLOBAL_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"GLOBAL_PROPERTIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::GLOBAL_PROPERTIES_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_ARRAY_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_ARRAY_BOILERPLATE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_COLLECTION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_COLLECTION_TABLE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_OBJECT_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_OBJECT_BOILERPLATE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"JS_UNCOMPILED_FUNCTION_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::JS_UNCOMPILED_FUNCTION_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAP_ABANDONED_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_ABANDONED_PROTOTYPE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAP_DEPRECATED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_DEPRECATED_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAP_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_DICTIONARY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAP_PROTOTYPE_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_PROTOTYPE_DICTIONARY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAP_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_PROTOTYPE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"MAP_STABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::MAP_STABLE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"NUMBER_STRING_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::NUMBER_STRING_CACHE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_DICTIONARY_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_ELEMENTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_PROPERTY_ARRAY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_PROPERTY_DICTIONARY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OBJECT_TO_CODE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OPTIMIZED_CODE_LITERALS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OPTIMIZED_CODE_LITERALS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"OTHER_CONTEXT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::OTHER_CONTEXT_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTOTYPE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_PROPERTY_ARRAY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_PROPERTY_DICTIONARY_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"PROTOTYPE_USERS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::PROTOTYPE_USERS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"REGEXP_MULTIPLE_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::REGEXP_MULTIPLE_CACHE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"RELOC_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::RELOC_INFO_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"RETAINED_MAPS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::RETAINED_MAPS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_LIST_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_LIST_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_INFOS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_INFOS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SERIALIZED_OBJECTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SERIALIZED_OBJECTS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"STRING_SPLIT_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::STRING_SPLIT_CACHE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"SOURCE_POSITION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::SOURCE_POSITION_TABLE_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE,
        );
        Self::DumpInstanceTypeData(
            this,
            stream,
            c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE,
        );
        op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"\"END\":{}}}".as_ptr(),
        );
    }

    pub unsafe fn CheckpointObjectStats(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(object_stats_mutex.p())));
        MemCopy(
            &raw mut (*this).object_counts_last_time_ as *mut rt::c_void,
            &raw mut (*this).object_counts_ as *const rt::c_void,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        MemCopy(
            &raw mut (*this).object_sizes_last_time_ as *mut rt::c_void,
            &raw mut (*this).object_sizes_ as *const rt::c_void,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        Self::ClearObjectStats(this, false);
    }
}

pub unsafe fn Log2ForSize(size: usize) -> i32 {
    (kSizetSize * 8 - 1).wrapping_sub(CountLeadingZeros_usize_64(size) as i32)
}

impl ObjectStats {
    pub unsafe fn HistogramIndexFromSize(this: *mut Self, size: usize) -> i32 {
        if size == 0 {
            return 0;
        }
        Log2ForSize(size).wrapping_add(1).wrapping_sub(Self::kFirstBucketShift).max(0).min(Self::kLastValueBucketIndex)
    }

    pub unsafe fn RecordObject(this: *mut Self, mut obj: Tagged_HeapObject, type_: i32, size: usize) {
        if !(*v8_flags.p()).trace_gc_object_stats_all_objects.to_bool() {
            return;
        }
        if obj.is_null() {
            return;
        }
        if TaggedImpl::<1, usize>::IsInMainCageBase(&raw mut obj.base) {
            vector_ObjectData::__Cr_emplace_back_T_1091_6fb65(
                &raw mut (*this).objects_main_,
                &mut ObjectStats_ObjectData {
                    address: V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(obj.address()),
                    size,
                    type_,
                },
            );
        } else if TaggedImpl::<1, usize>::IsInTrustedCageBase(&raw mut obj.base) {
            vector_ObjectData::__Cr_emplace_back_T_1091_6fb65(
                &raw mut (*this).objects_trusted_,
                &mut ObjectStats_ObjectData {
                    address: V8HeapCompressionSchemeImpl::<TrustedCage>::CompressObject(obj.address()),
                    size,
                    type_,
                },
            );
        } else {
            vector_ObjectData::__Cr_emplace_back_T_1091_6fb65(
                &raw mut (*this).objects_code_,
                &mut ObjectStats_ObjectData {
                    address: ExternalCodeCompressionScheme::CompressObject(obj.address()),
                    size,
                    type_,
                },
            );
        }
    }

    pub unsafe fn RecordObjectStats(
        this: *mut Self,
        obj: Tagged_HeapObject,
        type_: InstanceType,
        size: usize,
        over_allocated: usize,
    ) {
        let _cmp = CmpLEImpl(type_, instance_types::LAST_TYPE);
        rt::check!(_cmp, V8_Fatal, c"type <= LAST_TYPE");
        let p_1 = (&raw mut (*this).object_counts_ as *mut usize).offset(type_ as isize);
        *p_1 = (*p_1).wrapping_add(1);
        let p_2 = (&raw mut (*this).object_sizes_ as *mut usize).offset(type_ as isize);
        *p_2 = (*p_2).wrapping_add(size);
        let p_3 = ((&raw mut (*this).size_histogram_ as *mut [usize; 16]).offset(type_ as isize) as *mut usize)
            .offset(Self::HistogramIndexFromSize(this, size) as isize);
        *p_3 = (*p_3).wrapping_add(1);
        let p_4 = (&raw mut (*this).over_allocated_ as *mut usize).offset(type_ as isize);
        *p_4 = (*p_4).wrapping_add(over_allocated);
        let p_5 = ((&raw mut (*this).over_allocated_histogram_ as *mut [usize; 16]).offset(type_ as isize)
            as *mut usize)
            .offset(Self::HistogramIndexFromSize(this, size) as isize);
        *p_5 = (*p_5).wrapping_add(1);
        Self::RecordObject(this, obj, type_ as i32, size);
    }

    pub unsafe fn RecordVirtualObjectStats(
        this: *mut Self,
        obj: Tagged_HeapObject,
        typeEnum: ObjectStats_VirtualInstanceType,
        size: usize,
        over_allocated: usize,
    ) {
        let type_ = Self::FIRST_VIRTUAL_TYPE.wrapping_add(typeEnum);
        let p_1 = (&raw mut (*this).object_counts_ as *mut usize).offset(type_ as isize);
        *p_1 = (*p_1).wrapping_add(1);
        let p_2 = (&raw mut (*this).object_sizes_ as *mut usize).offset(type_ as isize);
        *p_2 = (*p_2).wrapping_add(size);
        let p_3 = ((&raw mut (*this).size_histogram_ as *mut [usize; 16]).offset(type_ as isize) as *mut usize)
            .offset(Self::HistogramIndexFromSize(this, size) as isize);
        *p_3 = (*p_3).wrapping_add(1);
        let p_4 = (&raw mut (*this).over_allocated_ as *mut usize).offset(type_ as isize);
        *p_4 = (*p_4).wrapping_add(over_allocated);
        let p_5 = ((&raw mut (*this).over_allocated_histogram_ as *mut [usize; 16]).offset(type_ as isize)
            as *mut usize)
            .offset(Self::HistogramIndexFromSize(this, size) as isize);
        *p_5 = (*p_5).wrapping_add(1);
        Self::RecordObject(this, obj, type_, size);
    }

    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Heap::isolate(Self::heap(this)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsCollectorImpl {
    pub heap_: *mut Heap,
    pub stats_: *mut ObjectStats,
    pub marking_state_: *mut NonAtomicMarkingState,
    pub virtual_objects_: unordered_set_21b2,
    pub external_resources_: unordered_set_usize,
    pub field_stats_collector_: FieldStatsCollector,
}

impl rt::Destroy for ObjectStatsCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectStatsCollectorImpl) { ObjectStatsCollectorImpl::dtor(this) }
}

impl ObjectStatsCollectorImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FieldStatsCollector::dtor(&raw mut (*this).field_stats_collector_);
        unordered_set_usize::__Cr_dtor_eee2f(&raw mut (*this).external_resources_);
        unordered_set_21b2::__Cr_dtor_eee2f(&raw mut (*this).virtual_objects_);
    }
}

pub type ObjectStatsCollectorImpl_Phase = u32;
impl ObjectStatsCollectorImpl {
    pub const kPhase0: ObjectStatsCollectorImpl_Phase = 0;
    pub const kPhase1: ObjectStatsCollectorImpl_Phase = 1;
    pub const kPhase2: ObjectStatsCollectorImpl_Phase = 2;

    pub const kNumberOfPhases: i32 = Self::kPhase2 as i32 + 1;
}

pub type ObjectStatsCollectorImpl_CollectFieldStats = i32;
pub mod object_stats_collector_impl_collect_field_stats {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}

pub type ObjectStatsCollectorImpl_CowMode = u32;
impl ObjectStatsCollectorImpl {
    pub const kCheckCow: ObjectStatsCollectorImpl_CowMode = 0;
    pub const kIgnoreCow: ObjectStatsCollectorImpl_CowMode = 1;

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Heap::isolate((*this).heap_) }

    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, stats: *mut ObjectStats) {
        (*this).heap_ = heap;
        (*this).stats_ = stats;
        (*this).marking_state_ = Heap::non_atomic_marking_state(heap);
        (*this).virtual_objects_ = unordered_set_21b2::new();
        (*this).external_resources_ = unordered_set_usize::new();
        (*this).field_stats_collector_ = FieldStatsCollector::new(
            (*this).heap_,
            &raw mut (*stats).tagged_fields_count_,
            &raw mut (*stats).embedder_fields_count_,
            &raw mut (*stats).inobject_smi_fields_count_,
            &raw mut (*stats).boxed_double_fields_count_,
            &raw mut (*stats).string_data_count_,
            &raw mut (*stats).raw_fields_count_,
        );
    }

    /// Blocklist for objects that should not be recorded using
    /// VirtualObjectStats and RecordSimpleVirtualObjectStats. For recording those
    /// objects dispatch to the low level ObjectStats::RecordObjectStats manually.
    pub unsafe fn ShouldRecordObject(
        this: *mut Self,
        obj: Tagged_HeapObject,
        check_cow_array: ObjectStatsCollectorImpl_CowMode,
    ) -> bool {
        if IsFixedArrayExact_Tagged_HeapObject(obj) {
            let fixed_array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            let cow_check = check_cow_array == Self::kIgnoreCow
                || !Self::IsCowArray(
                    this,
                    <internal_Tagged_c3d49<FixedArrayBase>>::internal_new_T_768_2b277::<FixedArray>(fixed_array),
                );
            return Self::CanRecordFixedArray(
                this,
                <internal_Tagged_c3d49<FixedArrayBase>>::internal_new_T_768_2b277::<FixedArray>(fixed_array),
            ) && cow_check;
        }
        if obj.base.SafeEquals_1(ReadOnlyRoots::new((*this).heap_).empty_property_array().base.base.base) {
            return false;
        }
        true
    }

    /// For HashTable it is possible to compute over allocated memory.
    pub unsafe fn RecordHashTableVirtualObjectStats_GlobalDictionary(
        this: *mut Self,
        parent: Tagged_HeapObject,
        hash_table: internal_Tagged_c3d49<GlobalDictionary>,
        type_: ObjectStats_VirtualInstanceType,
    ) {
        let over_allocated = (HashTableBase::Capacity(hash_table.op_arrow() as *const HashTableBase).wrapping_sub(
            HashTableBase::NumberOfElements(hash_table.op_arrow() as *const HashTableBase)
                .wrapping_add(HashTableBase::NumberOfDeletedElements(hash_table.op_arrow() as *const HashTableBase)),
        ) * HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153
            as u32)
            .wrapping_mul(kTaggedSize as u32) as usize;
        Self::RecordVirtualObjectStats(
            this,
            parent,
            hash_table.base,
            type_,
            HeapObject::Size(hash_table.op_arrow() as *const HeapObject) as usize,
            over_allocated,
            Self::kCheckCow,
        );
    }

    pub unsafe fn RecordHashTableVirtualObjectStats<Dictionary: Copy, const N: i32>(
        this: *mut Self,
        parent: Tagged_HeapObject,
        hash_table: internal_Tagged_c3d49<Dictionary>,
        type_: ObjectStats_VirtualInstanceType,
    ) {
        let over_allocated = HashTableBase::Capacity(hash_table.op_arrow() as *const HashTableBase)
            .wrapping_sub(
                HashTableBase::NumberOfElements(hash_table.op_arrow() as *const HashTableBase).wrapping_add(
                    HashTableBase::NumberOfDeletedElements(hash_table.op_arrow() as *const HashTableBase),
                ),
            )
            .wrapping_mul(N as u32)
            .wrapping_mul(kTaggedSize as u32) as usize;
        Self::RecordVirtualObjectStats(
            this,
            parent,
            hash_table.base,
            type_,
            HeapObject::Size(hash_table.op_arrow() as *const HeapObject) as usize,
            over_allocated,
            Self::kCheckCow,
        );
    }

    /// Gets size from |ob| and assumes no over allocating.
    pub unsafe fn RecordSimpleVirtualObjectStats(
        this: *mut Self,
        parent: Tagged_HeapObject,
        obj: Tagged_HeapObject,
        type_: ObjectStats_VirtualInstanceType,
    ) -> bool {
        Self::RecordVirtualObjectStats(
            this,
            parent,
            obj,
            type_,
            HeapObject::Size(obj.op_arrow()) as usize,
            ObjectStats::kNoOverAllocation,
            Self::kCheckCow,
        )
    }

    /// Records space wasted for property details and value (field type) slots
    /// in DescriptorArrays.
    pub unsafe fn RecordPotentialDescriptorArraySavingsStats(
        this: *mut Self,
        obj: internal_Tagged_c3d49<DescriptorArray>,
    ) {
        // The caller ensures that these stats were not recorded for this object yet.

        let mut wasted_value_slots_count = DescriptorArray::number_of_slack_descriptors(obj.op_arrow()) as i32;
        let mut range_1 = InternalIndex_Range::new(DescriptorArray::number_of_descriptors(obj.op_arrow()) as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                if !DescriptorArray::IsInitializedDescriptor(obj.op_arrow(), i) {
                    // This is a half-initialized DescriptorArray, don't read from it.
                    return;
                }
                let details = DescriptorArray::GetDetails(obj.op_arrow(), i);
                if details.location() != property_location::kField {
                    break 'next;
                }
                let field_type = DescriptorArray::GetFieldType(obj.op_arrow(), i);
                if IsAny(field_type) {
                    wasted_value_slots_count = wasted_value_slots_count.wrapping_add(1);
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if wasted_value_slots_count == 0 {
            return;
        }
        let wasted_value_slots_size = wasted_value_slots_count.wrapping_mul(kTaggedSize);
        ObjectStats::RecordVirtualObjectStats(
            (*this).stats_,
            obj.base,
            object_stats_virtual_instance_type::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE,
            wasted_value_slots_size as usize,
            ObjectStats::kNoOverAllocation,
        );
        // It should be possible to pack PropertyDetails into one byte.
        let wasted_details_space =
            DescriptorArray::number_of_all_descriptors(obj.op_arrow()) as i32 * (kTaggedSize - 1);
        ObjectStats::RecordVirtualObjectStats(
            (*this).stats_,
            obj.base,
            object_stats_virtual_instance_type::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE,
            wasted_details_space as usize,
            ObjectStats::kNoOverAllocation,
        );
    }

    pub unsafe fn RecordVirtualObjectStats(
        this: *mut Self,
        parent: Tagged_HeapObject,
        obj: Tagged_HeapObject,
        type_: ObjectStats_VirtualInstanceType,
        size: usize,
        over_allocated: usize,
        check_cow_array: ObjectStatsCollectorImpl_CowMode,
    ) -> bool {
        let _cmp = CmpLTImpl_usize_usize(over_allocated, size);
        rt::check!(_cmp, V8_Fatal, c"over_allocated < size");
        if !Self::SameLiveness(this, parent, obj) || !Self::ShouldRecordObject(this, obj, check_cow_array) {
            return false;
        }
        if __Cr_op_eq_T_T_6fbb5::<Tagged_HeapObject, Tagged_HeapObject>(
            unordered_set_21b2::find_Tagged_HeapObject_ref(&raw mut (*this).virtual_objects_, &raw const obj),
            unordered_set_21b2::__Cr_end_58833(&raw mut (*this).virtual_objects_),
        ) {
            unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(
                &raw mut (*this).virtual_objects_,
                &raw const obj,
            );
            ObjectStats::RecordVirtualObjectStats((*this).stats_, obj, type_, size, over_allocated);
            return true;
        }
        false
    }

    pub unsafe fn RecordExternalResourceStats(
        this: *mut Self,
        resource: usize,
        type_: ObjectStats_VirtualInstanceType,
        size: usize,
    ) {
        if __Cr_op_eq_T_T_6fbb5::<usize, usize>(
            unordered_set_usize::find_usize_ref(&raw mut (*this).external_resources_, &raw const resource),
            unordered_set_usize::__Cr_end_58833(&raw mut (*this).external_resources_),
        ) {
            unordered_set_usize::__Cr_insert_usize_ref_a9a43(&raw mut (*this).external_resources_, &raw const resource);
            ObjectStats::RecordVirtualObjectStats((*this).stats_, Tagged_HeapObject::new(), type_, size, 0);
        }
    }

    /// Details.
    pub unsafe fn RecordVirtualAllocationSiteDetails(this: *mut Self, site: internal_Tagged_c3d49<AllocationSite>) {
        if !AllocationSite::PointsToLiteral(site.op_arrow()) {
            return;
        }
        let boilerplate = AllocationSite::boilerplate(site.op_arrow());
        if IsJSArray_Tagged_HeapObject(boilerplate.base) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                site.base,
                boilerplate.base,
                object_stats_virtual_instance_type::JS_ARRAY_BOILERPLATE_TYPE,
            );
            // Array boilerplates cannot have properties.
        } else {
            Self::RecordVirtualObjectStats(
                this,
                site.base,
                boilerplate.base,
                object_stats_virtual_instance_type::JS_OBJECT_BOILERPLATE_TYPE,
                HeapObject::Size(boilerplate.op_arrow() as *const HeapObject) as usize,
                ObjectStats::kNoOverAllocation,
                Self::kCheckCow,
            );
            if JSReceiver::HasFastProperties(boilerplate.op_arrow() as *const JSReceiver) {
                // We'll mis-classify the empty_property_array here. Given that there is a
                // single instance, this is negligible.
                let properties = JSReceiver::property_array(boilerplate.op_arrow() as *const JSReceiver);
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    site.base,
                    properties.base,
                    object_stats_virtual_instance_type::BOILERPLATE_PROPERTY_ARRAY_TYPE,
                );
            } else {
                let properties = JSReceiver::property_dictionary(boilerplate.op_arrow() as *const JSReceiver);
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    site.base,
                    properties.base,
                    object_stats_virtual_instance_type::BOILERPLATE_PROPERTY_DICTIONARY_TYPE,
                );
            }
        }
        let elements = JSObject::elements(boilerplate.op_arrow());
        Self::RecordSimpleVirtualObjectStats(
            this,
            site.base,
            elements.base,
            object_stats_virtual_instance_type::BOILERPLATE_ELEMENTS_TYPE,
        );
    }

    pub unsafe fn RecordVirtualFunctionTemplateInfoDetails(
        this: *mut Self,
        fti: internal_Tagged_c3d49<FunctionTemplateInfo>,
    ) {
        // named_property_handler and indexed_property_handler are recorded as
        // INTERCEPTOR_INFO_TYPE.
        if !IsUndefined_Tagged_HeapObject(FunctionTemplateInfo::GetInstanceCallHandler(fti.op_arrow()).base) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                fti.base,
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<Undefined, FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                >(
                    FunctionTemplateInfo::GetInstanceCallHandler(fti.op_arrow()), SourceLocation::CurrentIfDebug()
                )
                .base,
                object_stats_virtual_instance_type::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE,
            );
        }
    }

    pub unsafe fn RecordVirtualJSGlobalObjectDetails(this: *mut Self, object: internal_Tagged_c3d49<JSGlobalObject>) {
        // Properties.
        let properties = JSGlobalObject::global_dictionary(object.op_arrow(), kAcquireLoad);
        Self::RecordHashTableVirtualObjectStats_GlobalDictionary(
            this,
            object.base,
            properties,
            object_stats_virtual_instance_type::GLOBAL_PROPERTIES_TYPE,
        );
        // Elements.
        let elements = JSObject::elements(object.op_arrow() as *const JSObject);
        Self::RecordSimpleVirtualObjectStats(
            this,
            object.base,
            elements.base,
            object_stats_virtual_instance_type::GLOBAL_ELEMENTS_TYPE,
        );
    }

    pub unsafe fn RecordVirtualJSObjectDetails(this: *mut Self, object: internal_Tagged_c3d49<JSObject>) {
        // JSGlobalObject is recorded separately.
        if IsJSGlobalObject_Tagged_HeapObject(object.base) {
            return;
        }
        // Uncompiled JSFunction has a separate type.
        if IsJSFunction_Tagged_HeapObject(object.base)
            && !JSFunction::is_compiled(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSFunction>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                IsolateForSandbox::new_Isolate(Self::isolate(this)),
            )
        {
            Self::RecordSimpleVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                object.base,
                object_stats_virtual_instance_type::JS_UNCOMPILED_FUNCTION_TYPE,
            );
        }
        // Properties.
        if JSReceiver::HasFastProperties(object.op_arrow() as *const JSReceiver) {
            let properties = JSReceiver::property_array(object.op_arrow() as *const JSReceiver);
            if properties.base.base.op_ne::<1>(ReadOnlyRoots::new((*this).heap_).empty_property_array().base.base.base)
            {
                let over_allocated =
                    Map::UnusedPropertyFields(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow())
                        .wrapping_mul(kTaggedSize) as usize;
                Self::RecordVirtualObjectStats(
                    this,
                    object.base,
                    properties.base,
                    if Map::is_prototype_map(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) {
                        object_stats_virtual_instance_type::PROTOTYPE_PROPERTY_ARRAY_TYPE
                    } else {
                        object_stats_virtual_instance_type::OBJECT_PROPERTY_ARRAY_TYPE
                    },
                    HeapObject::Size(properties.op_arrow() as *const HeapObject) as usize,
                    over_allocated,
                    Self::kCheckCow,
                );
            }
        } else {
            let properties = JSReceiver::property_dictionary(object.op_arrow() as *const JSReceiver);
            Self::RecordHashTableVirtualObjectStats::<
                NameDictionary,
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            >(
                this,
                object.base,
                properties,
                if Map::is_prototype_map(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) {
                    object_stats_virtual_instance_type::PROTOTYPE_PROPERTY_DICTIONARY_TYPE
                } else {
                    object_stats_virtual_instance_type::OBJECT_PROPERTY_DICTIONARY_TYPE
                },
            );
        }
        // Elements.
        let elements = JSObject::elements(object.op_arrow());
        if JSObject::HasDictionaryElements(object.op_arrow()) {
            Self::RecordHashTableVirtualObjectStats::<
                NumberDictionary,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            >(
                this,
                object.base,
                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, NumberDictionary>(
                    elements,
                    SourceLocation::CurrentIfDebug(),
                ),
                if IsJSArray_Tagged_HeapObject(object.base) {
                    object_stats_virtual_instance_type::ARRAY_DICTIONARY_ELEMENTS_TYPE
                } else {
                    object_stats_virtual_instance_type::OBJECT_DICTIONARY_ELEMENTS_TYPE
                },
            );
        } else if IsJSArray_Tagged_HeapObject(object.base) {
            if elements.base.base.op_ne::<1>(ReadOnlyRoots::new((*this).heap_).empty_fixed_array().base.base.base) {
                let elements_object_size = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut HeapObject::SafeSize(elements.op_arrow() as *const HeapObject),
                );
                let elements_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut FixedArrayBase::ulength(elements.op_arrow()),
                );
                let element_size =
                    rt::div(elements_object_size.wrapping_sub(FixedArrayBase::kHeaderSize), elements_len) as usize;
                let length: u32 = rt::f64_to_u32(Object::NumberValue_Tagged_Number(JSArray::length(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )));
                let over_allocated = elements_len.wrapping_sub(length) as usize * element_size;
                Self::RecordVirtualObjectStats(
                    this,
                    object.base,
                    elements.base,
                    object_stats_virtual_instance_type::ARRAY_ELEMENTS_TYPE,
                    HeapObject::Size(elements.op_arrow() as *const HeapObject) as usize,
                    over_allocated,
                    Self::kCheckCow,
                );
            }
        } else {
            Self::RecordSimpleVirtualObjectStats(
                this,
                object.base,
                elements.base,
                object_stats_virtual_instance_type::OBJECT_ELEMENTS_TYPE,
            );
        }
        // JSCollections.
        if IsJSCollection(object.base) {
            let maybe_table = JSCollection::table(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSCollection>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            if !IsUndefined(maybe_table) {
                // TODO(bmeurer): Properly compute over-allocation here.
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    object.base,
                    Cast_HeapObject_Object_Tagged(maybe_table, SourceLocation::CurrentIfDebug()),
                    object_stats_virtual_instance_type::JS_COLLECTION_TABLE_TYPE,
                );
            }
        }
    }
}

pub unsafe fn GetFeedbackSlotType(
    maybe_obj: Tagged_MaybeObject,
    kind: FeedbackSlotKind,
    isolate: *mut Isolate,
) -> ObjectStats_VirtualInstanceType {
    if maybe_obj.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
        return object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_OTHER_TYPE;
    }
    let obj = maybe_obj.base.GetHeapObjectOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>();
    match kind {
        feedback_slot_kind::kCall => {
            if obj.base.op_eq::<1>(
                FactoryBase::<Factory>::internal_uninitialized_symbol_c3e11(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ) {
                return object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE;
            }
            object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_CALL_TYPE
        }
        feedback_slot_kind::kLoadProperty
        | feedback_slot_kind::kLoadGlobalInsideTypeof
        | feedback_slot_kind::kLoadGlobalNotInsideTypeof
        | feedback_slot_kind::kLoadKeyed
        | feedback_slot_kind::kHasKeyed => {
            if obj.base.op_eq::<1>(
                FactoryBase::<Factory>::internal_uninitialized_symbol_c3e11(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ) {
                return object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE;
            }
            object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_LOAD_TYPE
        }
        feedback_slot_kind::kSetNamedSloppy
        | feedback_slot_kind::kSetNamedStrict
        | feedback_slot_kind::kDefineNamedOwn
        | feedback_slot_kind::kStoreGlobalSloppy
        | feedback_slot_kind::kStoreGlobalStrict
        | feedback_slot_kind::kSetKeyedSloppy
        | feedback_slot_kind::kSetKeyedStrict => {
            if obj.base.op_eq::<1>(
                FactoryBase::<Factory>::internal_uninitialized_symbol_c3e11(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ) {
                return object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE;
            }
            object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_STORE_TYPE
        }
        feedback_slot_kind::kBinaryOp | feedback_slot_kind::kCompareOp => {
            object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_ENUM_TYPE
        }
        _ => object_stats_virtual_instance_type::FEEDBACK_VECTOR_SLOT_OTHER_TYPE,
    }
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn RecordVirtualFeedbackVectorDetails(this: *mut Self, vector: internal_Tagged_c3d49<FeedbackVector>) {
        if __Cr_op_ne_T_T_abc4b::<Tagged_HeapObject, Tagged_HeapObject>(
            unordered_set_21b2::find_Tagged_HeapObject_ref(&raw mut (*this).virtual_objects_, &raw const vector.base),
            unordered_set_21b2::__Cr_end_58833(&raw mut (*this).virtual_objects_),
        ) {
            return;
        }
        // Manually insert the feedback vector into the virtual object list, since
        // we're logging its component parts separately.
        unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(
            &raw mut (*this).virtual_objects_,
            &raw const vector.base,
        );
        let mut calculated_size: usize = 0;
        // Log the feedback vector's header (fixed fields).
        let header_size =
            FeedbackVector::slots_start(vector.op_arrow()).base.address().wrapping_sub(vector.base.address());
        ObjectStats::RecordVirtualObjectStats(
            (*this).stats_,
            vector.base,
            object_stats_virtual_instance_type::FEEDBACK_VECTOR_HEADER_TYPE,
            header_size,
            ObjectStats::kNoOverAllocation,
        );
        calculated_size = calculated_size.wrapping_add(header_size);
        // Iterate over the feedback slots and log each one.
        if !SharedFunctionInfo::HasFeedbackMetadata(FeedbackVector::shared_function_info(vector.op_arrow()).op_arrow())
        {
            return;
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut it =
            FeedbackMetadataIterator::new_Tagged_FeedbackMetadata(FeedbackVector::metadata(vector.op_arrow()), no_gc);
        while FeedbackMetadataIterator::HasNext(&raw const it) {
            let slot = FeedbackMetadataIterator::Next(&raw mut it);
            // Log the entry (or entries) taken up by this slot.
            let slot_size = FeedbackMetadataIterator::entry_size(&raw const it).wrapping_mul(kTaggedSize) as usize;
            ObjectStats::RecordVirtualObjectStats(
                (*this).stats_,
                vector.base,
                GetFeedbackSlotType(
                    FeedbackVector::Get(vector.op_arrow(), slot),
                    FeedbackMetadataIterator::kind(&raw const it),
                    Heap::isolate((*this).heap_),
                ),
                slot_size,
                ObjectStats::kNoOverAllocation,
            );
            calculated_size = calculated_size.wrapping_add(slot_size);
            // Log the monomorphic/polymorphic helper objects that this slot owns.
            let mut i: i32 = 0;
            while i < FeedbackMetadataIterator::entry_size(&raw const it) {
                let raw_object = FeedbackVector::Get(vector.op_arrow(), slot.WithOffset(i));
                let mut object = Tagged_HeapObject::new();
                if raw_object
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut object,
                    )
                {
                    if IsCell_Tagged_HeapObject(object) || IsWeakFixedArray_Tagged_HeapObject(object) {
                        Self::RecordSimpleVirtualObjectStats(
                            this,
                            vector.base,
                            object,
                            object_stats_virtual_instance_type::FEEDBACK_VECTOR_ENTRY_TYPE,
                        );
                    }
                }
                i += 1;
            }
        }
        let _cmp = CmpEQImpl_usize_i32(calculated_size, HeapObject::Size(vector.op_arrow() as *const HeapObject));
        rt::check!(_cmp, V8_Fatal, c"calculated_size == vector->Size()");
    }

    pub unsafe fn RecordVirtualFixedArrayDetails(this: *mut Self, array: internal_Tagged_c3d49<FixedArray>) {
        if Self::IsCowArray(
            this,
            <internal_Tagged_c3d49<FixedArrayBase>>::internal_new_T_768_2b277::<FixedArray>(array),
        ) {
            Self::RecordVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                array.base,
                object_stats_virtual_instance_type::COW_ARRAY_TYPE,
                HeapObject::Size(array.op_arrow() as *const HeapObject) as usize,
                ObjectStats::kNoOverAllocation,
                Self::kIgnoreCow,
            );
        }
    }

    pub unsafe fn CollectStatistics(
        this: *mut Self,
        obj: Tagged_HeapObject,
        phase: ObjectStatsCollectorImpl_Phase,
        collect_field_stats: ObjectStatsCollectorImpl_CollectFieldStats,
    ) {
        let map = HeapObject::map(obj.op_arrow());
        let instance_type = Map::instance_type(map.op_arrow());
        rt::check!(
            !IsTrustedObject_InstanceType(instance_type) || OutsideSandboxOrInReadonlySpace(obj),
            V8_Fatal,
            c"InstanceTypeChecker::IsTrustedObject(instance_type) implies OutsideSandboxOrInReadonlySpace(obj)"
        );
        match phase {
            Self::kPhase0 => {
                if IsAllocationSite_InstanceType(instance_type) {
                    Self::RecordVirtualAllocationSiteDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AllocationSite>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
            }
            Self::kPhase1 => {
                if IsFeedbackVector_InstanceType(instance_type) {
                    Self::RecordVirtualFeedbackVectorDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FeedbackVector>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsMap_InstanceType(instance_type) {
                    Self::RecordVirtualMapDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsBytecodeArray_InstanceType(instance_type) {
                    Self::RecordVirtualBytecodeArrayDetails(
                        this,
                        TrustedCast_Tagged_HeapObject::<BytecodeArray>(obj, SourceLocation::CurrentIfDebug()),
                    );
                } else if IsInstructionStream_InstanceType(instance_type) {
                    Self::RecordVirtualCodeDetails(
                        this,
                        TrustedCast_Tagged_HeapObject::<InstructionStream>(obj, SourceLocation::CurrentIfDebug()),
                    );
                } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
                    Self::RecordVirtualFunctionTemplateInfoDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsJSGlobalObject_InstanceType(instance_type) {
                    Self::RecordVirtualJSGlobalObjectDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSGlobalObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsJSObject_InstanceType(instance_type) {
                    // This phase needs to come after RecordVirtualAllocationSiteDetails
                    // to properly split among boilerplates.
                    Self::RecordVirtualJSObjectDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsSharedFunctionInfo_InstanceType(instance_type) {
                    Self::RecordVirtualSharedFunctionInfoDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsContext_InstanceType(instance_type) {
                    Self::RecordVirtualContext(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Context>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsScript_InstanceType(instance_type) {
                    Self::RecordVirtualScriptDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsArrayBoilerplateDescription_InstanceType(instance_type) {
                    Self::RecordVirtualArrayBoilerplateDescription(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayBoilerplateDescription>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsFixedArrayExact_InstanceType(instance_type) {
                    // Has to go last as it triggers too eagerly.
                    Self::RecordVirtualFixedArrayDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
            }
            Self::kPhase2 => {
                let mut over_allocated = ObjectStats::kNoOverAllocation;
                if IsExternalString_InstanceType(instance_type) {
                    // This has to be in Phase2 to avoid conflicting with recording Script
                    // sources. We still want to run RecordObjectStats after though.
                    Self::RecordVirtualExternalStringDetails(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsJSObject_InstanceType(instance_type) {
                    over_allocated =
                        Map::instance_size(map.op_arrow()).wrapping_sub(Map::UsedInstanceSize(map.op_arrow())) as usize;
                }
                let recorded = Self::RecordObjectStats(
                    this,
                    obj,
                    instance_type,
                    HeapObject::Size(obj.op_arrow()) as usize,
                    over_allocated,
                );
                if recorded && IsDescriptorArray_InstanceType(instance_type) {
                    // This DescriptorArray has just been recorded, append stats about
                    // potentially wasted memory in the object.
                    Self::RecordPotentialDescriptorArraySavingsStats(
                        this,
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DescriptorArray>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
                if collect_field_stats == object_stats_collector_impl_collect_field_stats::kYes {
                    FieldStatsCollector::RecordStats(&raw mut (*this).field_stats_collector_, obj);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn CollectGlobalStatistics(this: *mut Self) {
        // FixedArray.
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            Heap::serialized_objects((*this).heap_),
            object_stats_virtual_instance_type::SERIALIZED_OBJECTS_TYPE,
        );
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            Heap::smi_string_cache((*this).heap_).base,
            object_stats_virtual_instance_type::NUMBER_STRING_CACHE_TYPE,
        );
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            Heap::double_string_cache((*this).heap_).base,
            object_stats_virtual_instance_type::NUMBER_STRING_CACHE_TYPE,
        );
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            Heap::string_split_cache((*this).heap_).base,
            object_stats_virtual_instance_type::STRING_SPLIT_CACHE_TYPE,
        );
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            Heap::regexp_split_cache((*this).heap_).base,
            object_stats_virtual_instance_type::STRING_SPLIT_CACHE_TYPE,
        );
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            Heap::regexp_multiple_cache((*this).heap_).base,
            object_stats_virtual_instance_type::REGEXP_MULTIPLE_CACHE_TYPE,
        );
        // WeakArrayList.
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            internal_Cast_T_SourceLocation_520_d1ea1::<WeakArrayList, WeakArrayList>(
                Heap::script_list((*this).heap_),
                SourceLocation::CurrentIfDebug(),
            )
            .base,
            object_stats_virtual_instance_type::SCRIPT_LIST_TYPE,
        );
    }

    pub unsafe fn RecordObjectStats(
        this: *mut Self,
        obj: Tagged_HeapObject,
        type_: InstanceType,
        size: usize,
        over_allocated: usize,
    ) -> bool {
        if __Cr_op_eq_T_T_6fbb5::<Tagged_HeapObject, Tagged_HeapObject>(
            unordered_set_21b2::find_Tagged_HeapObject_ref(&raw mut (*this).virtual_objects_, &raw const obj),
            unordered_set_21b2::__Cr_end_58833(&raw mut (*this).virtual_objects_),
        ) {
            ObjectStats::RecordObjectStats((*this).stats_, obj, type_, size, over_allocated);
            return true;
        }
        false
    }

    pub unsafe fn CanRecordFixedArray(this: *mut Self, array: internal_Tagged_c3d49<FixedArrayBase>) -> bool {
        let roots = ReadOnlyRoots::new((*this).heap_);
        array.base.base.op_ne::<1>(roots.empty_fixed_array().base.base.base)
            && array.base.base.op_ne::<1>(roots.empty_slow_element_dictionary().base.base.base)
            && array.base.base.op_ne::<1>(roots.empty_property_dictionary().base.base.base)
    }

    pub unsafe fn IsCowArray(this: *mut Self, array: internal_Tagged_c3d49<FixedArrayBase>) -> bool {
        HeapObject::map(array.op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq::<1>(ReadOnlyRoots::new((*this).heap_).fixed_cow_array_map().base.base.base)
    }

    pub unsafe fn SameLiveness(this: *mut Self, obj1: Tagged_HeapObject, obj2: Tagged_HeapObject) -> bool {
        if obj1.is_null() || obj2.is_null() {
            return true;
        }
        let obj1_marked =
            MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState((*this).heap_, (*this).marking_state_, obj1);
        let obj2_marked =
            MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState((*this).heap_, (*this).marking_state_, obj2);
        obj1_marked == obj2_marked
    }

    pub unsafe fn RecordVirtualMapDetails(this: *mut Self, map: internal_Tagged_c3d49<Map>) {
        // TODO(mlippautz): map->dependent_code(): DEPENDENT_CODE_TYPE.

        // For Map we want to distinguish between various different states
        // to get a better picture of what's going on in MapSpace. This
        // method computes the virtual instance type to use for a given map,
        // using MAP_TYPE for regular maps that aren't special in any way.
        if Map::is_prototype_map(map.op_arrow()) {
            if Map::is_dictionary_map(map.op_arrow()) {
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    Tagged_HeapObject::new(),
                    map.base,
                    object_stats_virtual_instance_type::MAP_PROTOTYPE_DICTIONARY_TYPE,
                );
            } else if Map::is_abandoned_prototype_map(map.op_arrow()) {
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    Tagged_HeapObject::new(),
                    map.base,
                    object_stats_virtual_instance_type::MAP_ABANDONED_PROTOTYPE_TYPE,
                );
            } else {
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    Tagged_HeapObject::new(),
                    map.base,
                    object_stats_virtual_instance_type::MAP_PROTOTYPE_TYPE,
                );
            }
        } else if Map::is_deprecated(map.op_arrow()) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                map.base,
                object_stats_virtual_instance_type::MAP_DEPRECATED_TYPE,
            );
        } else if Map::is_dictionary_map(map.op_arrow()) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                map.base,
                object_stats_virtual_instance_type::MAP_DICTIONARY_TYPE,
            );
        } else if Map::is_stable(map.op_arrow()) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                map.base,
                object_stats_virtual_instance_type::MAP_STABLE_TYPE,
            );
        } else {
            // This will be logged as MAP_TYPE in Phase2.
        }
        // V8_ENABLE_WEBASSEMBLY
        let mut array = <internal_Tagged_c3d49<DescriptorArray>>::new();
        if Map::owns_descriptors(map.op_arrow()) && !IsAnyWasmObjectMap(map) && {
            array = Map::instance_descriptors(map.op_arrow());
            array.base.base.op_ne::<1>(ReadOnlyRoots::new((*this).heap_).empty_descriptor_array().base.base.base)
        } {
            // Generally DescriptorArrays have their own instance type already
            // (DESCRIPTOR_ARRAY_TYPE), but we'd like to be able to tell which
            // of those are for (abandoned) prototypes, and which of those are
            // owned by deprecated maps.
            let mut recorded = false;
            if Map::is_prototype_map(map.op_arrow()) {
                recorded = Self::RecordSimpleVirtualObjectStats(
                    this,
                    map.base,
                    array.base,
                    object_stats_virtual_instance_type::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE,
                );
            } else if Map::is_deprecated(map.op_arrow()) {
                recorded = Self::RecordSimpleVirtualObjectStats(
                    this,
                    map.base,
                    array.base,
                    object_stats_virtual_instance_type::DEPRECATED_DESCRIPTOR_ARRAY_TYPE,
                );
            }
            if recorded {
                // This DescriptorArray has just been recorded, append stats about
                // potentially wasted memory in the object.
                Self::RecordPotentialDescriptorArraySavingsStats(this, array);
            }
            let enum_cache = DescriptorArray::enum_cache(array.op_arrow());
            Self::RecordSimpleVirtualObjectStats(
                this,
                array.base,
                EnumCache::keys(enum_cache.op_arrow()).base,
                object_stats_virtual_instance_type::ENUM_KEYS_CACHE_TYPE,
            );
            Self::RecordSimpleVirtualObjectStats(
                this,
                array.base,
                EnumCache::indices(enum_cache.op_arrow()).base,
                object_stats_virtual_instance_type::ENUM_INDICES_CACHE_TYPE,
            );
        }
        if Map::is_prototype_map(map.op_arrow()) {
            let mut prototype_info = <internal_Tagged_c3d49<PrototypeInfo>>::new();
            if Map::TryGetPrototypeInfo(map.op_arrow(), &raw mut prototype_info) {
                let users = PrototypeInfo::prototype_users(prototype_info.op_arrow()).base;
                if IsWeakFixedArray(users) {
                    Self::RecordSimpleVirtualObjectStats(
                        this,
                        map.base,
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
                            users,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .base,
                        object_stats_virtual_instance_type::PROTOTYPE_USERS_TYPE,
                    );
                }
            }
        }
    }

    pub unsafe fn RecordVirtualScriptDetails(this: *mut Self, script: internal_Tagged_c3d49<Script>) {
        Self::RecordSimpleVirtualObjectStats(
            this,
            script.base,
            Script::infos(script.op_arrow()).base,
            object_stats_virtual_instance_type::SCRIPT_INFOS_TYPE,
        );
        // Log the size of external source code.
        let raw_source = Tagged_Object::new_TaggedImpl_1_usize(Script::source(script.op_arrow()).base.base);
        if IsExternalString(raw_source) {
            // The contents of external strings aren't on the heap, so we have to record
            // them manually. The on-heap String object is recorded independently in
            // the normal pass.
            let string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ExternalString>(
                raw_source,
                SourceLocation::CurrentIfDebug(),
            );
            let resource = ExternalString::resource(string.op_arrow(), Self::isolate(this)) as usize;
            let off_heap_size = ExternalString::ExternalPayloadSize(string.op_arrow()) as usize;
            Self::RecordExternalResourceStats(
                this,
                resource,
                if String_::IsOneByteRepresentation(string.op_arrow() as *const String_) {
                    object_stats_virtual_instance_type::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE
                } else {
                    object_stats_virtual_instance_type::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE
                },
                off_heap_size,
            );
        } else if IsString(raw_source) {
            let source = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                raw_source,
                SourceLocation::CurrentIfDebug(),
            );
            Self::RecordSimpleVirtualObjectStats(
                this,
                script.base,
                source.base,
                if String_::IsOneByteRepresentation(source.op_arrow()) {
                    object_stats_virtual_instance_type::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE
                } else {
                    object_stats_virtual_instance_type::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE
                },
            );
        }
    }

    pub unsafe fn RecordVirtualExternalStringDetails(this: *mut Self, string: internal_Tagged_c3d49<ExternalString>) {
        // Track the external string resource size in a separate category.

        let resource = ExternalString::resource(string.op_arrow(), Self::isolate(this)) as usize;
        let off_heap_size = ExternalString::ExternalPayloadSize(string.op_arrow()) as usize;
        Self::RecordExternalResourceStats(
            this,
            resource,
            if String_::IsOneByteRepresentation(string.op_arrow() as *const String_) {
                object_stats_virtual_instance_type::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE
            } else {
                object_stats_virtual_instance_type::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE
            },
            off_heap_size,
        );
    }

    pub unsafe fn RecordVirtualSharedFunctionInfoDetails(
        this: *mut Self,
        info: internal_Tagged_c3d49<SharedFunctionInfo>,
    ) {
        // Uncompiled SharedFunctionInfo gets its own category.
        if !SharedFunctionInfo::is_compiled(info.op_arrow()) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                info.base,
                object_stats_virtual_instance_type::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE,
            );
        }
    }

    pub unsafe fn RecordVirtualArrayBoilerplateDescription(
        this: *mut Self,
        description: internal_Tagged_c3d49<ArrayBoilerplateDescription>,
    ) {
        Self::RecordVirtualObjectsForConstantPoolOrEmbeddedObjects(
            this,
            description.base,
            ArrayBoilerplateDescription::constant_elements(description.op_arrow()).base,
            object_stats_virtual_instance_type::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE,
        );
    }

    /// Specific recursion into constant pool or embedded code objects. Records
    /// FixedArrays and Tuple2.
    pub unsafe fn RecordVirtualObjectsForConstantPoolOrEmbeddedObjects(
        this: *mut Self,
        parent: Tagged_HeapObject,
        object: Tagged_HeapObject,
        type_: ObjectStats_VirtualInstanceType,
    ) {
        if IsInaccessible(object) {
            return;
        }
        if !Self::RecordSimpleVirtualObjectStats(this, parent, object, type_) {
            return;
        }
        if IsFixedArrayExact_Tagged_HeapObject(object) {
            let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                array.op_arrow() as *const FixedArrayBase,
            ));
            for i in 0..array_len {
                let entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                if !IsHeapObject(entry) {
                    continue;
                }
                Self::RecordVirtualObjectsForConstantPoolOrEmbeddedObjects(
                    this,
                    array.base,
                    Cast_HeapObject_Object_Tagged(entry, SourceLocation::CurrentIfDebug()),
                    type_,
                );
            }
        }
    }

    pub unsafe fn RecordVirtualBytecodeArrayDetails(this: *mut Self, bytecode: internal_Tagged_c3d49<BytecodeArray>) {
        Self::RecordSimpleVirtualObjectStats(
            this,
            bytecode.base,
            BytecodeArray::constant_pool(bytecode.op_arrow()).base,
            object_stats_virtual_instance_type::BYTECODE_ARRAY_CONSTANT_POOL_TYPE,
        );
        // FixedArrays on constant pool are used for holding descriptor information.
        // They are shared with optimized code.
        let constant_pool = BytecodeArray::constant_pool(bytecode.op_arrow());
        let constant_pool_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TrustedFixedArrayBase::ulength(constant_pool.op_arrow() as *const TrustedFixedArrayBase),
        );
        for i in 0..constant_pool_len {
            let entry = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                constant_pool.op_arrow() as *const TaggedArrayBase_bb52,
                i,
            );
            if IsFixedArrayExact(entry) {
                Self::RecordVirtualObjectsForConstantPoolOrEmbeddedObjects(
                    this,
                    constant_pool.base,
                    Cast_HeapObject_Object_Tagged(entry, SourceLocation::CurrentIfDebug()),
                    object_stats_virtual_instance_type::EMBEDDED_OBJECT_TYPE,
                );
            }
        }
        Self::RecordSimpleVirtualObjectStats(
            this,
            bytecode.base,
            BytecodeArray::handler_table(bytecode.op_arrow()).base,
            object_stats_virtual_instance_type::BYTECODE_ARRAY_HANDLER_TABLE_TYPE,
        );
        if BytecodeArray::HasSourcePositionTable(bytecode.op_arrow()) {
            Self::RecordSimpleVirtualObjectStats(
                this,
                bytecode.base,
                BytecodeArray::SourcePositionTable(bytecode.op_arrow()).base,
                object_stats_virtual_instance_type::SOURCE_POSITION_TABLE_TYPE,
            );
        }
    }
}

pub unsafe fn CodeKindToVirtualInstanceType(kind: CodeKind) -> ObjectStats_VirtualInstanceType {
    match kind {
        code_kind::BYTECODE_HANDLER => return object_stats_virtual_instance_type::BYTECODE_HANDLER,
        code_kind::FOR_TESTING => return object_stats_virtual_instance_type::FOR_TESTING,
        code_kind::FOR_TESTING_JS => return object_stats_virtual_instance_type::FOR_TESTING_JS,
        code_kind::BUILTIN => return object_stats_virtual_instance_type::BUILTIN,
        code_kind::REGEXP => return object_stats_virtual_instance_type::REGEXP,
        code_kind::WASM_FUNCTION => return object_stats_virtual_instance_type::WASM_FUNCTION,
        code_kind::WASM_TO_CAPI_FUNCTION => return object_stats_virtual_instance_type::WASM_TO_CAPI_FUNCTION,
        code_kind::WASM_TO_JS_FUNCTION => return object_stats_virtual_instance_type::WASM_TO_JS_FUNCTION,
        code_kind::JS_TO_WASM_FUNCTION => return object_stats_virtual_instance_type::JS_TO_WASM_FUNCTION,
        code_kind::C_WASM_ENTRY => return object_stats_virtual_instance_type::C_WASM_ENTRY,
        code_kind::INTERPRETED_FUNCTION => return object_stats_virtual_instance_type::INTERPRETED_FUNCTION,
        code_kind::BASELINE => return object_stats_virtual_instance_type::BASELINE,
        code_kind::MAGLEV => return object_stats_virtual_instance_type::MAGLEV,
        code_kind::TURBOFAN_JS => return object_stats_virtual_instance_type::TURBOFAN_JS,
        code_kind::WASM_STACK_ENTRY => return object_stats_virtual_instance_type::WASM_STACK_ENTRY,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn RecordVirtualCodeDetails(this: *mut Self, istream: internal_Tagged_c3d49<InstructionStream>) {
        let mut code = <internal_Tagged_c3d49<Code>>::new();
        if !InstructionStream::TryGetCode(istream.op_arrow(), &raw mut code, kAcquireLoad) {
            return;
        }
        Self::RecordSimpleVirtualObjectStats(
            this,
            Tagged_HeapObject::new(),
            istream.base,
            CodeKindToVirtualInstanceType(Code::kind(code.op_arrow())),
        );
        Self::RecordSimpleVirtualObjectStats(
            this,
            istream.base,
            InstructionStream::relocation_info(istream.op_arrow()).base,
            object_stats_virtual_instance_type::RELOC_INFO_TYPE,
        );
        if CodeKindIsOptimizedJSFunction(Code::kind(code.op_arrow())) {
            let source_position_table =
                Tagged_Object::new_TaggedImpl_1_usize(Code::source_position_table(code.op_arrow()).base.base);
            if IsHeapObject(source_position_table) {
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    istream.base,
                    Cast_HeapObject_Object_Tagged(source_position_table, SourceLocation::CurrentIfDebug()),
                    object_stats_virtual_instance_type::SOURCE_POSITION_TABLE_TYPE,
                );
            }
            Self::RecordSimpleVirtualObjectStats(
                this,
                istream.base,
                Code::deoptimization_data(code.op_arrow()).base,
                object_stats_virtual_instance_type::DEOPTIMIZATION_DATA_TYPE,
            );
            let input_data = Code::deoptimization_data(code.op_arrow());
            if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                input_data.op_arrow() as *const TrustedFixedArrayBase,
            )) > 0
            {
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    Code::deoptimization_data(code.op_arrow()).base,
                    DeoptimizationData::LiteralArray(input_data.op_arrow()).base,
                    object_stats_virtual_instance_type::OPTIMIZED_CODE_LITERALS_TYPE,
                );
            }
        }
        let mode_mask = RelocInfo::EmbeddedObjectModeMask();
        {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_Code(it, code, mode_mask);
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                'next: {
                    let target = RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ));
                    if IsInaccessible(target) {
                        break 'next;
                    }
                    if IsFixedArrayExact_Tagged_HeapObject(target) {
                        Self::RecordVirtualObjectsForConstantPoolOrEmbeddedObjects(
                            this,
                            istream.base,
                            Cast_HeapObject_HeapObject_Tagged(target, SourceLocation::CurrentIfDebug()),
                            object_stats_virtual_instance_type::EMBEDDED_OBJECT_TYPE,
                        );
                    }
                }
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }

    pub unsafe fn RecordVirtualContext(this: *mut Self, context: internal_Tagged_c3d49<Context>) {
        if IsNativeContext_Tagged_HeapObject(context.base) {
            Self::RecordObjectStats(
                this,
                context.base,
                instance_types::NATIVE_CONTEXT_TYPE,
                HeapObject::Size(context.op_arrow() as *const HeapObject) as usize,
                ObjectStats::kNoOverAllocation,
            );
            if IsWeakArrayList(Context::retained_maps(context.op_arrow())) {
                Self::RecordSimpleVirtualObjectStats(
                    this,
                    context.base,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
                        Context::retained_maps(context.op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                    object_stats_virtual_instance_type::RETAINED_MAPS_TYPE,
                );
            }
        } else if Context::IsFunctionContext(context.op_arrow()) {
            Self::RecordObjectStats(
                this,
                context.base,
                instance_types::FUNCTION_CONTEXT_TYPE,
                HeapObject::Size(context.op_arrow() as *const HeapObject) as usize,
                ObjectStats::kNoOverAllocation,
            );
        } else {
            Self::RecordSimpleVirtualObjectStats(
                this,
                Tagged_HeapObject::new(),
                context.base,
                object_stats_virtual_instance_type::OTHER_CONTEXT_TYPE,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsVisitor {
    pub live_collector_: *mut ObjectStatsCollectorImpl,
    pub dead_collector_: *mut ObjectStatsCollectorImpl,
    pub heap_: *mut Heap,
    pub marking_state_: *mut NonAtomicMarkingState,
    pub phase_: ObjectStatsCollectorImpl_Phase,
}

impl ObjectStatsVisitor {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        live_collector: *mut ObjectStatsCollectorImpl,
        dead_collector: *mut ObjectStatsCollectorImpl,
        phase: ObjectStatsCollectorImpl_Phase,
    ) -> Self {
        Self {
            live_collector_: live_collector,
            dead_collector_: dead_collector,
            heap_: heap,
            marking_state_: Heap::non_atomic_marking_state(heap),
            phase_: phase,
        }
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, obj: Tagged_HeapObject) {
        if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState((*this).heap_, (*this).marking_state_, obj) {
            ObjectStatsCollectorImpl::CollectStatistics(
                (*this).live_collector_,
                obj,
                (*this).phase_,
                object_stats_collector_impl_collect_field_stats::kYes,
            );
        } else {
            ObjectStatsCollectorImpl::CollectStatistics(
                (*this).dead_collector_,
                obj,
                (*this).phase_,
                object_stats_collector_impl_collect_field_stats::kNo,
            );
        }
    }
}

pub unsafe fn IterateHeap(heap: *mut Heap, visitor: *mut ObjectStatsVisitor) {
    // We don't perform a GC while collecting object stats but need this scope for
    // the nested SafepointScope inside CombinedHeapObjectIterator.
    rt::local!(iterator, CombinedHeapObjectIterator);
    CombinedHeapObjectIterator::ctor(iterator, heap, HeapObjectIterator::kNoFiltering);
    let _iterator = rt::guard(iterator);
    let mut obj = CombinedHeapObjectIterator::Next(iterator);
    while !obj.is_null() {
        'next: {
            if IsInaccessible(obj) {
                break 'next;
            }
            ObjectStatsVisitor::Visit(visitor, obj);
        }
        obj = CombinedHeapObjectIterator::Next(iterator);
    }
}

impl ObjectStatsCollector {
    /// Collects type information of live and dead objects. Requires mark bits to
    /// be present.
    pub unsafe fn Collect(this: *mut Self) {
        rt::local!(live_collector, ObjectStatsCollectorImpl);
        ObjectStatsCollectorImpl::ctor(live_collector, (*this).heap_, (*this).live_);
        let _live_collector = rt::guard(live_collector);
        rt::local!(dead_collector, ObjectStatsCollectorImpl);
        ObjectStatsCollectorImpl::ctor(dead_collector, (*this).heap_, (*this).dead_);
        let _dead_collector = rt::guard(dead_collector);
        ObjectStatsCollectorImpl::CollectGlobalStatistics(live_collector);
        for i in 0..ObjectStatsCollectorImpl::kNumberOfPhases {
            let mut visitor = ObjectStatsVisitor::new(
                (*this).heap_,
                live_collector,
                dead_collector,
                i as ObjectStatsCollectorImpl_Phase,
            );
            IterateHeap((*this).heap_, &raw mut visitor);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats {
    pub heap_: *mut Heap,
    /// Object counts and used memory by InstanceType.
    pub object_counts_: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub object_counts_last_time_: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub object_sizes_: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub object_sizes_last_time_: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    /// Approximation of overallocated memory by InstanceType.
    pub over_allocated_: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    /// Detailed histograms by InstanceType.
    pub size_histogram_: [[usize; ObjectStats::kNumberOfBuckets as usize]; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub over_allocated_histogram_:
        [[usize; ObjectStats::kNumberOfBuckets as usize]; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub tagged_fields_count_: usize,
    pub embedder_fields_count_: usize,
    pub inobject_smi_fields_count_: usize,
    pub boxed_double_fields_count_: usize,
    pub string_data_count_: usize,
    pub raw_fields_count_: usize,
    pub objects_main_: vector_ObjectData,
    pub objects_trusted_: vector_ObjectData,
    pub objects_code_: vector_ObjectData,
}

impl ObjectStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ObjectData::__Cr_dtor_6810b(&raw mut (*this).objects_code_);
        vector_ObjectData::__Cr_dtor_6810b(&raw mut (*this).objects_trusted_);
        vector_ObjectData::__Cr_dtor_6810b(&raw mut (*this).objects_main_);
    }

    pub const kNoOverAllocation: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats_ObjectData {
    pub address: u32,
    pub size: usize,
    pub type_: i32,
}

impl ObjectStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).objects_main_ = vector_ObjectData::new();
        (*this).objects_trusted_ = vector_ObjectData::new();
        (*this).objects_code_ = vector_ObjectData::new();
        Self::ClearObjectStats(this, true);
    }
}

/// See description on VIRTUAL_INSTANCE_TYPE_LIST.
pub type ObjectStats_VirtualInstanceType = i32;
pub mod object_stats_virtual_instance_type {
    pub const BYTECODE_HANDLER: i32 = 0;
    pub const FOR_TESTING: i32 = 1;
    pub const FOR_TESTING_JS: i32 = 2;
    pub const BUILTIN: i32 = 3;
    pub const REGEXP: i32 = 4;
    pub const WASM_FUNCTION: i32 = 5;
    pub const WASM_TO_CAPI_FUNCTION: i32 = 6;
    pub const WASM_TO_JS_FUNCTION: i32 = 7;
    pub const JS_TO_WASM_FUNCTION: i32 = 8;
    pub const C_WASM_ENTRY: i32 = 9;
    pub const INTERPRETED_FUNCTION: i32 = 10;
    pub const BASELINE: i32 = 11;
    pub const MAGLEV: i32 = 12;
    pub const TURBOFAN_JS: i32 = 13;
    pub const WASM_STACK_ENTRY: i32 = 14;
    pub const ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE: i32 = 15;
    pub const ARRAY_DICTIONARY_ELEMENTS_TYPE: i32 = 16;
    pub const ARRAY_ELEMENTS_TYPE: i32 = 17;
    pub const BOILERPLATE_ELEMENTS_TYPE: i32 = 18;
    pub const BOILERPLATE_PROPERTY_ARRAY_TYPE: i32 = 19;
    pub const BOILERPLATE_PROPERTY_DICTIONARY_TYPE: i32 = 20;
    pub const BYTECODE_ARRAY_CONSTANT_POOL_TYPE: i32 = 21;
    pub const BYTECODE_ARRAY_HANDLER_TABLE_TYPE: i32 = 22;
    pub const COW_ARRAY_TYPE: i32 = 23;
    pub const DEOPTIMIZATION_DATA_TYPE: i32 = 24;
    pub const DEPENDENT_CODE_TYPE: i32 = 25;
    pub const DEPRECATED_DESCRIPTOR_ARRAY_TYPE: i32 = 26;
    pub const EMBEDDED_OBJECT_TYPE: i32 = 27;
    pub const ENUM_KEYS_CACHE_TYPE: i32 = 28;
    pub const ENUM_INDICES_CACHE_TYPE: i32 = 29;
    pub const FEEDBACK_VECTOR_ENTRY_TYPE: i32 = 30;
    pub const FEEDBACK_VECTOR_HEADER_TYPE: i32 = 31;
    pub const FEEDBACK_VECTOR_SLOT_CALL_TYPE: i32 = 32;
    pub const FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE: i32 = 33;
    pub const FEEDBACK_VECTOR_SLOT_ENUM_TYPE: i32 = 34;
    pub const FEEDBACK_VECTOR_SLOT_LOAD_TYPE: i32 = 35;
    pub const FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE: i32 = 36;
    pub const FEEDBACK_VECTOR_SLOT_OTHER_TYPE: i32 = 37;
    pub const FEEDBACK_VECTOR_SLOT_STORE_TYPE: i32 = 38;
    pub const FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE: i32 = 39;
    pub const FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE: i32 = 40;
    pub const GLOBAL_ELEMENTS_TYPE: i32 = 41;
    pub const GLOBAL_PROPERTIES_TYPE: i32 = 42;
    pub const JS_ARRAY_BOILERPLATE_TYPE: i32 = 43;
    pub const JS_COLLECTION_TABLE_TYPE: i32 = 44;
    pub const JS_OBJECT_BOILERPLATE_TYPE: i32 = 45;
    pub const JS_UNCOMPILED_FUNCTION_TYPE: i32 = 46;
    pub const MAP_ABANDONED_PROTOTYPE_TYPE: i32 = 47;
    pub const MAP_DEPRECATED_TYPE: i32 = 48;
    pub const MAP_DICTIONARY_TYPE: i32 = 49;
    pub const MAP_PROTOTYPE_DICTIONARY_TYPE: i32 = 50;
    pub const MAP_PROTOTYPE_TYPE: i32 = 51;
    pub const MAP_STABLE_TYPE: i32 = 52;
    pub const NUMBER_STRING_CACHE_TYPE: i32 = 53;
    pub const OBJECT_DICTIONARY_ELEMENTS_TYPE: i32 = 54;
    pub const OBJECT_ELEMENTS_TYPE: i32 = 55;
    pub const OBJECT_PROPERTY_ARRAY_TYPE: i32 = 56;
    pub const OBJECT_PROPERTY_DICTIONARY_TYPE: i32 = 57;
    pub const OBJECT_TO_CODE_TYPE: i32 = 58;
    pub const OPTIMIZED_CODE_LITERALS_TYPE: i32 = 59;
    pub const OTHER_CONTEXT_TYPE: i32 = 60;
    pub const PROTOTYPE_DESCRIPTOR_ARRAY_TYPE: i32 = 61;
    pub const PROTOTYPE_PROPERTY_ARRAY_TYPE: i32 = 62;
    pub const PROTOTYPE_PROPERTY_DICTIONARY_TYPE: i32 = 63;
    pub const PROTOTYPE_USERS_TYPE: i32 = 64;
    pub const REGEXP_MULTIPLE_CACHE_TYPE: i32 = 65;
    pub const RELOC_INFO_TYPE: i32 = 66;
    pub const RETAINED_MAPS_TYPE: i32 = 67;
    pub const SCRIPT_LIST_TYPE: i32 = 68;
    pub const SCRIPT_INFOS_TYPE: i32 = 69;
    pub const SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE: i32 = 70;
    pub const SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE: i32 = 71;
    pub const SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE: i32 = 72;
    pub const SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE: i32 = 73;
    pub const SERIALIZED_OBJECTS_TYPE: i32 = 74;
    pub const STRING_SPLIT_CACHE_TYPE: i32 = 75;
    pub const STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE: i32 = 76;
    pub const STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE: i32 = 77;
    pub const SOURCE_POSITION_TABLE_TYPE: i32 = 78;
    pub const UNCOMPILED_SHARED_FUNCTION_INFO_TYPE: i32 = 79;
    pub const WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE: i32 = 80;
    pub const WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE: i32 = 81;
    pub const WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE: i32 = 82;
    pub const LAST_VIRTUAL_TYPE: i32 = WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE;
}

impl ObjectStats {
    /// ObjectStats are kept in two arrays, counts and sizes. Related stats are
    /// stored in a contiguous linear buffer. Stats groups are stored one after
    /// another.
    pub const FIRST_VIRTUAL_TYPE: i32 = instance_types::LAST_TYPE as i32 + 1;

    pub const OBJECT_STATS_COUNT: i32 =
        Self::FIRST_VIRTUAL_TYPE + object_stats_virtual_instance_type::LAST_VIRTUAL_TYPE + 1;

    #[inline]
    pub unsafe fn object_count_last_gc(this: *mut Self, index: usize) -> usize {
        *(&raw mut (*this).object_counts_last_time_ as *mut usize).add(index)
    }

    #[inline]
    pub unsafe fn object_size_last_gc(this: *mut Self, index: usize) -> usize {
        *(&raw mut (*this).object_sizes_last_time_ as *mut usize).add(index)
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap_ }

    /// <32
    pub const kFirstBucketShift: i32 = 5;

    /// >=1M
    pub const kLastBucketShift: i32 = 20;

    pub const kNumberOfBuckets: i32 = Self::kLastBucketShift - Self::kFirstBucketShift + 1;

    pub const kLastValueBucketIndex: i32 = Self::kLastBucketShift - Self::kFirstBucketShift;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsCollector {
    pub heap_: *mut Heap,
    pub live_: *mut ObjectStats,
    pub dead_: *mut ObjectStats,
}

impl ObjectStatsCollector {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, live: *mut ObjectStats, dead: *mut ObjectStats) -> Self {
        Self { heap_: heap, live_: live, dead_: dead }
    }
}
