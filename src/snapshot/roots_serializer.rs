// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/roots-serializer.cc, src/snapshot/roots-serializer.h

use std::ptr;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::bitset::{__bitset, bitset};
use crate::src::base::flags::Flags;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::serializer::{ObjectCacheIndexMap, Serializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use rt::{Place as _, Ptr, Text as _};

/// Base class for serializer that iterate over roots. Also maintains a cache
/// that can be used to share non-root objects with other serializers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsSerializer {
    pub base: Serializer,
    pub first_root_to_be_serialized: RootIndex,
    pub root_has_been_serialized: bitset<1147, __bitset<18, 1147>>,
    pub object_cache_index_map: ObjectCacheIndexMap,
    /// Indicates whether we only serialized hash tables that we can rehash.
    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub can_be_rehashed: bool,
}

rt::derives!(RootsSerializer, base: Serializer);

impl RootsSerializer {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ROOTS_SERIALIZER_VTABLE));
        self.object_cache_index_map.destroy();
        Serializer::destroy(self);
    }

    #[inline]
    pub unsafe fn can_be_rehashed(&self) -> bool { self.can_be_rehashed }

    #[inline]
    pub unsafe fn root_has_been_serialized(&self, root_index: RootIndex) -> bool {
        self.root_has_been_serialized.test(root_index as usize)
    }

    #[inline]
    pub unsafe fn is_root_and_has_been_serialized(&self, obj: TaggedHeapObject) -> bool {
        let mut root_index = RootIndex::UndefinedValue;
        self.root_index_map().lookup(obj, root_index.p()) && self.root_has_been_serialized(root_index)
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
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const RootsSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut RootsSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut RootsSerializer, u32, ExternalPointerTag) -> bool,
}

pub static ROOTS_SERIALIZER_VTABLE: rt::Const<(rt::VTable<RootsSerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootsSerializerVtable {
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
        synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        serialize_deferred_object: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Serializer).serialize_deferred_object(rt::same_bytes(p1))
        },
        serialize_object_impl: |p0, p1, p2| rt::pure_virtual(),
        must_be_deferred: |p0, p1| unsafe { Ptr::new(p0 as *mut Serializer).must_be_deferred(rt::same_bytes(p1)) },
        serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
            Ptr::new(p0 as *mut Serializer).serialize_sliced_strings_as_sequential_strings()
        },
        serialize_read_only_pointers_as_raw_data: |p0| unsafe {
            Ptr::new(p0 as *mut Serializer).serialize_read_only_pointers_as_raw_data()
        },
        trusted_serializer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Serializer).trusted_serializer_mut();
            p_.raw()
        },
        serialize_trusted_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Serializer).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
        },
    },
},));

impl RootsSerializer {
    /// The serializer expects that all roots before |first_root_to_be_serialized|
    /// are already serialized.
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        flags: Flags<u32, u32, u32>,
        first_root_to_be_serialized: RootIndex,
    ) {
        Serializer::construct(self, isolate, flags);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ROOTS_SERIALIZER_VTABLE));
        self.m().first_root_to_be_serialized = first_root_to_be_serialized;
        self.root_has_been_serialized.construct();
        self.m().object_cache_index_map = ObjectCacheIndexMap::new(isolate.heap_mut());
        self.m().can_be_rehashed = true;
        for i in 0..first_root_to_be_serialized as usize {
            Ptr::to(&mut self.root_has_been_serialized.index_mut(i)).assign(true);
        }
    }

    /// Serializes |object| if not previously seen and returns its cache index.
    pub unsafe fn serialize_in_object_cache(&self, heap_object: Handle_2<HeapObject>) -> i32 {
        let mut index: i32 = 0;
        if !self.object_cache_index_map.lookup_or_insert(heap_object.deref_heap_object(), index.p()) {
            // This object is not part of the object cache yet. Add it to the cache so
            // we can refer to it via cache index from the delegating snapshot.
            self.serialize_object(heap_object, SerializerDeserializerSlotType::AnySlot);
        }
        index
    }

    pub unsafe fn synchronize(&self, tag: SyncTag) {
        self.sink.put(SerializerDeserializer::SYNCHRONIZE, c"Synchronize".p());
    }

    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let roots_table = self.isolate().roots_table();
        if start.eq(roots_table.begin().add(self.first_root_to_be_serialized as u32).base) {
            // Serializing the root list needs special handling:
            // - Only root list elements that have been fully serialized can be
            //   referenced using ROOT_ARRAY bytecodes.
            let current = start;
            while current.lt(end.base) {
                self.serialize_root_object(current);
                let root_index = current.sub(roots_table.begin().base);
                self.root_has_been_serialized.set_with_pos(root_index, true);
                current.inc::<{ SLOT_DATA_SIZE_USIZE }>();
            }
        } else {
            Serializer::visit_root_pointers(self, root, description, start, end);
        }
    }

    pub unsafe fn check_rehashability(&self, obj: TaggedHeapObject) {
        if !self.can_be_rehashed {
            return;
        }
        if !obj.needs_rehashing() {
            return;
        }
        if obj.can_be_rehashed() {
            return;
        }
        self.m().can_be_rehashed = false;
    }
}
