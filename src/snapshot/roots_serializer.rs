// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/roots-serializer.cc, src/snapshot/roots-serializer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::bitset::{__bitset, bitset};
use crate::src::base::flags::Flags;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE, SlotBase};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::snapshot::serializer::{ObjectCacheIndexMap, Serializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::address_map::RootIndexMap;

/// Base class for serializer that iterate over roots. Also maintains a cache
/// that can be used to share non-root objects with other serializers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsSerializer {
    pub base: Serializer,
    pub first_root_to_be_serialized: RootIndex,
    pub root_has_been_serialized: bitset<1146, __bitset<18, 1146>>,
    pub object_cache_index_map: ObjectCacheIndexMap,
    /// Indicates whether we only serialized hash tables that we can rehash.
    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub can_be_rehashed: bool,
}

impl RootsSerializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(ROOTS_SERIALIZER_VTABLE);
        ObjectCacheIndexMap::destroy(&raw mut (*this).object_cache_index_map);
        Serializer::destroy(this as *mut Serializer);
    }

    #[inline]
    pub unsafe fn can_be_rehashed(this: *const Self) -> bool { (*this).can_be_rehashed }

    #[inline]
    pub unsafe fn root_has_been_serialized(this: *const Self, root_index: RootIndex) -> bool {
        bitset::<1146, __bitset<18, 1146>>::test(&raw const (*this).root_has_been_serialized, root_index as usize)
    }

    #[inline]
    pub unsafe fn is_root_and_has_been_serialized(this: *const Self, obj: TaggedHeapObject) -> bool {
        let mut root_index = RootIndex::UndefinedValue;
        RootIndexMap::lookup(Serializer::root_index_map(this as *const Serializer), obj, &raw mut root_index)
            && Self::root_has_been_serialized(this, root_index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsSerializerVtable {
    pub destroy: unsafe fn(*mut RootsSerializer),
    pub delete: unsafe fn(*mut RootsSerializer),
    pub visit_root_pointers: unsafe fn(*mut RootsSerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut RootsSerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut RootsSerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut RootsSerializer, usize, usize),
    pub synchronize: unsafe fn(*mut RootsSerializer, u32),
    pub collector: unsafe fn(*const RootsSerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut RootsSerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut RootsSerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut RootsSerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const RootsSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut RootsSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut RootsSerializer, u32, ExternalPointerTag) -> bool,
}

pub static ROOTS_SERIALIZER_VTABLE: rt::Const<(rt::VTable<RootsSerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootsSerializerVtable {
        destroy: RootsSerializer::destroy,
        delete: |p0| unsafe {
            RootsSerializer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootsSerializer::visit_root_pointers(p0, Root::from_raw(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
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
        synchronize: |p0, p1| unsafe { RootsSerializer::synchronize(p0, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        serialize_deferred_object: |p0, p1| unsafe {
            Serializer::serialize_deferred_object(p0 as *mut Serializer, rt::same_bytes(p1))
        },
        serialize_object_impl: |p0, p1, p2| rt::pure_virtual(),
        must_be_deferred: |p0, p1| unsafe { Serializer::must_be_deferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
        serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
            Serializer::serialize_sliced_strings_as_sequential_strings(p0 as *const Serializer)
        },
        trusted_serializer: |p0| unsafe { Serializer::trusted_serializer_mut(p0 as *mut Serializer) },
        serialize_trusted_external_reference: |p0, p1, p2| unsafe {
            Serializer::serialize_trusted_external_reference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
        },
    },
},));

impl RootsSerializer {
    /// The serializer expects that all roots before |first_root_to_be_serialized|
    /// are already serialized.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: Flags<u32, u32, u32>,
        first_root_to_be_serialized: RootIndex,
    ) {
        Serializer::construct(this as *mut Serializer, isolate, flags);
        *(this as *mut *const rt::Table) = rt::table!(ROOTS_SERIALIZER_VTABLE);
        (*this).first_root_to_be_serialized = first_root_to_be_serialized;
        bitset::<1146, __bitset<18, 1146>>::construct(&raw mut (*this).root_has_been_serialized);
        (*this).object_cache_index_map = ObjectCacheIndexMap::new(Isolate::heap_mut(isolate));
        (*this).can_be_rehashed = true;
        for i in 0..first_root_to_be_serialized as usize {
            __bit_reference::<__bitset<18, 1146>>::assign(
                &mut bitset::<1146, __bitset<18, 1146>>::index_mut(&raw mut (*this).root_has_been_serialized, i),
                true,
            );
        }
    }

    /// Serializes |object| if not previously seen and returns its cache index.
    pub unsafe fn serialize_in_object_cache(this: *mut Self, heap_object: Handle<HeapObject>) -> i32 {
        let mut index: i32 = 0;
        if !ObjectCacheIndexMap::lookup_or_insert(
            &raw mut (*this).object_cache_index_map,
            heap_object.deref_heap_object(),
            &raw mut index,
        ) {
            // This object is not part of the object cache yet. Add it to the cache so
            // we can refer to it via cache index from the delegating snapshot.
            Serializer::serialize_object(this as *mut Serializer, heap_object, SerializerDeserializerSlotType::AnySlot);
        }
        index
    }

    pub unsafe fn synchronize(this: *mut Self, tag: SyncTag) {
        SnapshotByteSink::put(&raw mut (*this).base.sink, SerializerDeserializer::SYNCHRONIZE, c"Synchronize".as_ptr());
    }

    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let roots_table = Isolate::roots_table(Serializer::isolate(this as *const Serializer));
        if start.base.eq(RootsTable::begin(roots_table).base.add((*this).first_root_to_be_serialized as u32).base) {
            // Serializing the root list needs special handling:
            // - Only root list elements that have been fully serialized can be
            //   referenced using ROOT_ARRAY bytecodes.
            let mut current = start;
            while current.base.lt(end.base) {
                Serializer::serialize_root_object(this as *mut Serializer, current);
                let root_index = current.base.sub::<{ SLOT_DATA_SIZE_USIZE }>(RootsTable::begin(roots_table).base);
                bitset::<1146, __bitset<18, 1146>>::set_with_pos(
                    &raw mut (*this).root_has_been_serialized,
                    root_index,
                    true,
                );
                SlotBase::<FullObjectSlot, usize, 8>::inc(&raw mut current.base);
            }
        } else {
            Serializer::visit_root_pointers(this as *mut Serializer, root, description, start, end);
        }
    }

    pub unsafe fn check_rehashability(this: *mut Self, obj: TaggedHeapObject) {
        if !(*this).can_be_rehashed {
            return;
        }
        if !HeapObject::needs_rehashing(obj.arrow()) {
            return;
        }
        if HeapObject::can_be_rehashed(obj.arrow()) {
            return;
        }
        (*this).can_be_rehashed = false;
    }
}
