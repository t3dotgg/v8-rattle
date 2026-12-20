// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/roots-serializer.cc, src/snapshot/roots-serializer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__bit_reference::__bit_reference___bitset_18_1146_1;
use crate::lib::bitset::bitset_1146;
use crate::src::base::flags::Flags;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::snapshot::serializer::{ObjectCacheIndexMap, Serializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_SlotType, serializer_deserializer_slot_type,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::address_map::RootIndexMap;

impl RootsSerializer {
    /// The serializer expects that all roots before |first_root_to_be_serialized|
    /// are already serialized.
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: Flags<u32, u32>,
        first_root_to_be_serialized: RootIndex,
    ) {
        Serializer::ctor(this as *mut Serializer, isolate, flags);
        *(this as *mut *const rt::Table) = &raw const RootsSerializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).first_root_to_be_serialized_ = first_root_to_be_serialized;
        bitset_1146::__Cr_ctor_b211b(&raw mut (*this).root_has_been_serialized_);
        (*this).object_cache_index_map_ = ObjectCacheIndexMap::new(Isolate::heap(isolate));
        (*this).can_be_rehashed_ = true;
        for i in 0..first_root_to_be_serialized as usize {
            __bit_reference___bitset_18_1146_1::op_assign(
                &mut bitset_1146::op_index(&raw mut (*this).root_has_been_serialized_, i),
                true,
            );
        }
    }

    /// Serializes |object| if not previously seen and returns its cache index.
    pub unsafe fn SerializeInObjectCache(this: *mut Self, heap_object: Handle<HeapObject>) -> i32 {
        let mut index: i32 = 0;
        if !ObjectCacheIndexMap::LookupOrInsert(
            &raw mut (*this).object_cache_index_map_,
            heap_object.internal_op_deref_const_34859(),
            &raw mut index,
        ) {
            // This object is not part of the object cache yet. Add it to the cache so
            // we can refer to it via cache index from the delegating snapshot.
            Serializer::SerializeObject(
                this as *mut Serializer,
                heap_object,
                serializer_deserializer_slot_type::kAnySlot,
            );
        }
        index
    }

    pub unsafe fn Synchronize(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        SnapshotByteSink::Put(
            &raw mut (*this).base.sink_,
            SerializerDeserializer::kSynchronize,
            c"Synchronize".as_ptr(),
        );
    }

    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let roots_table = Isolate::roots_table(Serializer::isolate(this as *const Serializer));
        if start.base.op_eq(
            RootsTable::begin(roots_table)
                .base
                .internal_op_add_u32_const_8235e((*this).first_root_to_be_serialized_ as u32)
                .base,
        ) {
            // Serializing the root list needs special handling:
            // - Only root list elements that have been fully serialized can be
            //   referenced using kRootArray bytecodes.
            let mut current = start;
            while current.base.op_lt(end.base) {
                Serializer::SerializeRootObject(this as *mut Serializer, current);
                let root_index =
                    current.base.op_sub_T::<{ internal_kSlotDataSize_e5c4a }>(RootsTable::begin(roots_table).base);
                bitset_1146::set_usize(&raw mut (*this).root_has_been_serialized_, root_index, true);
                SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut current.base);
            }
        } else {
            Serializer::VisitRootPointers(this as *mut Serializer, root, description, start, end);
        }
    }

    pub unsafe fn CheckRehashability(this: *mut Self, obj: Tagged_HeapObject) {
        if !(*this).can_be_rehashed_ {
            return;
        }
        if !HeapObject::NeedsRehashing(obj.op_arrow()) {
            return;
        }
        if HeapObject::CanBeRehashed(obj.op_arrow()) {
            return;
        }
        (*this).can_be_rehashed_ = false;
    }
}

/// Base class for serializer that iterate over roots. Also maintains a cache
/// that can be used to share non-root objects with other serializers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsSerializer {
    pub base: Serializer,
    pub first_root_to_be_serialized_: RootIndex,
    pub root_has_been_serialized_: bitset_1146,
    pub object_cache_index_map_: ObjectCacheIndexMap,
    /// Indicates whether we only serialized hash tables that we can rehash.
    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub can_be_rehashed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsSerializer_vtable {
    pub destroy: unsafe fn(*mut RootsSerializer),
    pub delete: unsafe fn(*mut RootsSerializer),
    pub VisitRootPointers: unsafe fn(*mut RootsSerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RootsSerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RootsSerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RootsSerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut RootsSerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RootsSerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut RootsSerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut RootsSerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut RootsSerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const RootsSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut RootsSerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut RootsSerializer, u32, ExternalPointerTag) -> bool,
}

pub static RootsSerializer_VTABLE: rt::Const<(rt::VTable<RootsSerializer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootsSerializer_vtable {
        destroy: RootsSerializer::dtor,
        delete: |p0| unsafe {
            RootsSerializer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootsSerializer::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: RootsSerializer::Synchronize,
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        SerializeDeferredObject: |p0, p1| unsafe {
            Serializer::SerializeDeferredObject(p0 as *mut Serializer, rt::same_bytes(p1))
        },
        SerializeObjectImpl: |p0, p1, p2| rt::pure_virtual(),
        MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
        SerializeSlicedStringsAsSequentialStrings: |p0| unsafe {
            Serializer::SerializeSlicedStringsAsSequentialStrings(p0 as *const Serializer)
        },
        trusted_serializer: |p0| unsafe { Serializer::trusted_serializer(p0 as *mut Serializer) },
        SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
            Serializer::SerializeTrustedExternalReference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
        },
    },
},));

impl RootsSerializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const RootsSerializer_VTABLE.0.0.slots as *const rt::Table;
        ObjectCacheIndexMap::dtor(&raw mut (*this).object_cache_index_map_);
        Serializer::dtor(this as *mut Serializer);
    }

    #[inline]
    pub unsafe fn can_be_rehashed(this: *const Self) -> bool { (*this).can_be_rehashed_ }

    #[inline]
    pub unsafe fn root_has_been_serialized(this: *const Self, root_index: RootIndex) -> bool {
        bitset_1146::test(&raw const (*this).root_has_been_serialized_, root_index as usize)
    }

    #[inline]
    pub unsafe fn IsRootAndHasBeenSerialized(this: *const Self, obj: Tagged_HeapObject) -> bool {
        let mut root_index: RootIndex = 0;
        RootIndexMap::Lookup(Serializer::root_index_map(this as *const Serializer), obj, &raw mut root_index)
            && Self::root_has_been_serialized(this, root_index)
    }
}
