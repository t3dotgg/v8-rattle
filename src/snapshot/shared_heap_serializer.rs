// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-serializer.cc, src/snapshot/shared-heap-serializer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::vector_Tagged_Object;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_usize_CheckOnFailure_i32;
use crate::src::common::globals::{GarbageCollector, PtrComprCageBase};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, handle_HeapObject};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::compressed_slots::OffHeapCompressedObjectSlot;
use crate::src::objects::heap_object::{HeapObject, IsInternalizedString_Tagged_HeapObject, IsString_Tagged_HeapObject};
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::slots::{FullObjectSlot, SlotBase_OffHeapObjectSlot_u32_4, internal_kSlotDataSize_4d82c};
use crate::src::objects::string::String_;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag, root};
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::{Serializer, Serializer_ObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_SlotType, serializer_deserializer_slot_type,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;

impl SharedHeapSerializer {
    pub unsafe fn CanBeInSharedOldSpace(obj: Tagged_HeapObject) -> bool {
        if ReadOnlyHeap::Contains_Tagged_HeapObject(obj) {
            return false;
        }
        if IsString_Tagged_HeapObject(obj) {
            return IsInternalizedString_Tagged_HeapObject(obj)
                || String_::IsInPlaceInternalizable_Tagged_String_(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
        }
        false
    }

    pub unsafe fn ShouldBeInSharedHeapObjectCache(obj: Tagged_HeapObject) -> bool {
        // To keep the shared heap object cache lean, only include objects that should
        // not be duplicated. Currently, that is only internalized strings. In-place
        // internalizable strings will still be allocated in the shared heap by the
        // deserializer, but do not need to be kept alive forever in the cache.
        if Self::CanBeInSharedOldSpace(obj) {
            if IsInternalizedString_Tagged_HeapObject(obj) {
                return true;
            }
        }
        false
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, flags: Flags<u32, u32>) {
        RootsSerializer::ctor(this as *mut RootsSerializer, isolate, flags, root_index::kFirstStrongRoot);
        *(this as *mut *const rt::Table) = &raw const SharedHeapSerializer_VTABLE.0.0.slots as *const rt::Table;
        TrustedSectionSerializer::ctor(&raw mut (*this).trusted_serializer_, isolate, this as *mut Serializer);
        if Self::ShouldReconstructSharedHeapObjectCacheForTesting(this) {
            Self::ReconstructSharedHeapObjectCacheForTesting(this);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SharedHeapSerializer_VTABLE.0.0.slots as *const rt::Table;
        Serializer::OutputStatistics(this as *mut Serializer, c"SharedHeapSerializer".as_ptr());
        TrustedSectionSerializer::dtor(&raw mut (*this).trusted_serializer_);
        RootsSerializer::dtor(this as *mut RootsSerializer);
    }

    /// Terminate the shared heap object cache with an undefined value and
    /// serialize the string table..
    pub unsafe fn FinalizeSerialization(this: *mut Self) {
        // This is called after serialization of the startup and context snapshots
        // which entries are added to the shared heap object cache. Terminate the
        // cache with an undefined.
        let mut undefined = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer))
                .undefined_value()
                .base
                .base
                .base,
        );
        RootVisitor::VisitRootPointer(
            this as *mut RootVisitor,
            root::kSharedHeapObjectCache,
            std::ptr::null::<i8>(),
            FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut undefined as *mut TaggedImpl<1, usize>),
        );
        // When v8_flags.shared_string_table is true, all internalized and
        // internalizable-in-place strings are in the shared heap.
        Self::SerializeStringTable(this, Isolate::string_table(Serializer::isolate(this as *const Serializer)));
        Serializer::SerializeDeferredObjects(this as *mut Serializer);
        TrustedSectionSerializer::FinishSection(&raw mut (*this).trusted_serializer_);
        Serializer::FinishUntrustedSection(this as *mut Serializer);
    }

    /// If |obj| can be serialized in the shared heap snapshot then add it to the
    /// shared heap object cache if not already present and emit a
    /// SharedHeapObjectCache bytecode into |sink|. Returns whether this was
    /// successful.
    pub unsafe fn SerializeUsingSharedHeapObjectCache(
        this: *mut Self,
        sink: *mut SnapshotByteSink,
        obj: Handle<HeapObject>,
    ) -> bool {
        if !Self::ShouldBeInSharedHeapObjectCache(obj.internal_op_deref_const_34859()) {
            return false;
        }
        let cache_index = RootsSerializer::SerializeInObjectCache(this as *mut RootsSerializer, obj);
        // When testing deserialization of a snapshot from a live Isolate where there
        // is also a shared Isolate, the shared object cache needs to be extended
        // because the live isolate may have had new internalized strings that were
        // not present in the startup snapshot to be serialized.
        if Self::ShouldReconstructSharedHeapObjectCacheForTesting(this) {
            let existing_cache = Isolate::shared_heap_object_cache(Isolate::shared_space_isolate(Serializer::isolate(
                this as *const Serializer,
            )));
            let existing_cache_size = vector_Tagged_Object::size(existing_cache);
            // This is strictly < because the existing cache contains the terminating
            // undefined value, which the reconstructed cache does not.
            if checked_cast_usize_CheckOnFailure_i32(cache_index) == existing_cache_size.wrapping_sub(1) {
                let roots = ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer));
                Tagged_Object::op_assign(
                    vector_Tagged_Object::back(existing_cache),
                    obj.internal_op_deref_const_34859().base,
                );
                vector_Tagged_Object::__Cr_push_back_T_780bf(
                    existing_cache,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
                );
            }
        }
        SnapshotByteSink::Put(sink, SerializerDeserializer::kSharedHeapObjectCache, c"SharedHeapObjectCache".as_ptr());
        SnapshotByteSink::PutUint30(sink, cache_index as u32, c"shared_heap_object_cache_index".as_ptr());
        true
    }

    pub unsafe fn SerializeStringTable(this: *mut Self, string_table: *mut StringTable) {
        // A StringTable is serialized as:
        //
        //   N : int
        //   string 1
        //   string 2
        //   ...
        //   string N
        //
        // Notably, the hashmap structure, including empty and deleted elements, is
        // not serialized.

        SnapshotByteSink::PutUint30(
            &raw mut (*this).base.base.sink_,
            StringTable::NumberOfElements(string_table) as u32,
            c"String table number of elements".as_ptr(),
        );
        // Custom RootVisitor which walks the string table, but only serializes the
        // string entries. This is an inline class to be able to access the non-public
        // SerializeObject method.
        let mut string_table_visitor =
            SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor::new(this);
        StringTable::IterateElements(
            Isolate::string_table(Serializer::isolate(this as *const Serializer)),
            &raw mut string_table_visitor as *mut RootVisitor,
        );
    }
}

/// Custom RootVisitor which walks the string table, but only serializes the
/// string entries. This is an inline class to be able to access the non-public
/// SerializeObject method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor {
    pub base: RootVisitor,
    pub serializer_: *mut SharedHeapSerializer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor_vtable {
    pub destroy: unsafe fn(*mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor),
    pub delete: unsafe fn(*mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor),
    pub VisitRootPointers: unsafe fn(
        *mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor,
        Root,
        *const i8,
        usize,
        usize,
    ),
    pub VisitRootPointer: unsafe fn(
        *mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor,
        Root,
        *const i8,
        usize,
    ),
    pub VisitCompressedRootPointers: unsafe fn(
        *mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor,
        Root,
        *const i8,
        usize,
        usize,
    ),
    pub VisitRunningCode:
        unsafe fn(*mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor, usize, usize),
    pub Synchronize: unsafe fn(
        *mut SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor,
        VisitorSynchronization_SyncTag,
    ),
    pub collector: unsafe fn(
        *const SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor,
    ) -> GarbageCollector,
}

pub static SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor_VTABLE: rt::Const<(
    rt::VTable<SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor_vtable {
        destroy: SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor::dtor,
        delete: |p0| unsafe {
            SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor::VisitRootPointers(
                p0,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor::VisitCompressedRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
    },
},));

impl SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(serializer: *mut SharedHeapSerializer) -> Self {
        let mut this = Self { base: RootVisitor::new(), serializer_: serializer };
        this.base.vptr =
            &raw const SharedHeapSerializer_SerializeStringTable_SharedHeapSerializerStringTableVisitor_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        let isolate = Serializer::isolate((*this).serializer_ as *const Serializer);
        let mut current = start;
        while current.base.base.op_lt(end.base.base) {
            let obj =
                current.base.internal_load_PtrComprCageBase_const_df077(PtrComprCageBase::new_Isolate_ptr(isolate));
            if IsHeapObject(obj) {
                Serializer::SerializeObject(
                    (*this).serializer_ as *mut Serializer,
                    handle_HeapObject(Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug()), isolate),
                    serializer_deserializer_slot_type::kAnySlot,
                );
            }
            SlotBase_OffHeapObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(&raw mut current.base.base);
        }
    }
}

impl SharedHeapSerializer {
    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        // Objects in the shared heap cannot depend on per-Isolate roots but can
        // depend on RO roots since sharing objects requires sharing the RO space.
        let raw = obj.internal_op_deref_const_34859();
        if RootsSerializer::IsRootAndHasBeenSerialized(this as *const RootsSerializer, raw)
            && Serializer::SerializeRoot(this as *mut Serializer, raw)
        {
            return;
        }
        if Serializer::SerializeReadOnlyObjectReference(
            this as *mut Serializer,
            obj.internal_op_deref_const_34859(),
            &raw mut (*this).base.base.sink_,
        ) {
            return;
        }
        let raw = obj.internal_op_deref_const_34859();
        if Serializer::SerializeBackReference(this as *mut Serializer, raw) {
            return;
        }
        RootsSerializer::CheckRehashability(this as *mut RootsSerializer, raw);
        let mut object_serializer =
            Serializer_ObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.base.sink_);
        let _object_serializer = rt::guard(&raw mut object_serializer);
        Serializer_ObjectSerializer::Serialize(&raw mut object_serializer, slot_type);
    }

    pub unsafe fn ShouldReconstructSharedHeapObjectCacheForTesting(this: *const Self) -> bool {
        // When the live Isolate being serialized is not a client Isolate, there's no
        // need to reconstruct the shared heap object cache because it is not actually
        // shared.
        Serializer::reconstruct_read_only_and_shared_object_caches_for_testing(this as *const Serializer)
            && Isolate::has_shared_space(Serializer::isolate(this as *const Serializer))
    }

    pub unsafe fn ReconstructSharedHeapObjectCacheForTesting(this: *mut Self) {
        let cache = Isolate::shared_heap_object_cache(Isolate::shared_space_isolate(Serializer::isolate(
            this as *const Serializer,
        )));
        // Don't reconstruct the final element, which is always undefined and marks
        // the end of the cache, since serializing the live Isolate may extend the
        // shared object cache.
        let mut i: usize = 0;
        let size = vector_Tagged_Object::size(cache);
        while i < size.wrapping_sub(1) {
            let obj = Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
                Cast_HeapObject_Object_Tagged(
                    *vector_Tagged_Object::__Cr_at_usize_ca7ed(cache, i),
                    SourceLocation::CurrentIfDebug(),
                ),
                Serializer::isolate(this as *const Serializer),
            );
            RootsSerializer::SerializeInObjectCache(this as *mut RootsSerializer, obj);
            i = i.wrapping_add(1);
        }
    }
}

/// SharedHeapSerializer serializes objects that should be in the shared heap in
/// the shared Isolate during startup. Currently the shared heap is only in use
/// behind flags (e.g. --shared-string-table). When it is not in use, its
/// contents are deserialized into each Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializer {
    pub base: RootsSerializer,
    pub trusted_serializer_: TrustedSectionSerializer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializer_vtable {
    pub destroy: unsafe fn(*mut SharedHeapSerializer),
    pub delete: unsafe fn(*mut SharedHeapSerializer),
    pub VisitRootPointers: unsafe fn(*mut SharedHeapSerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut SharedHeapSerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut SharedHeapSerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut SharedHeapSerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut SharedHeapSerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const SharedHeapSerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut SharedHeapSerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut SharedHeapSerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut SharedHeapSerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const SharedHeapSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut SharedHeapSerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut SharedHeapSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for SharedHeapSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedHeapSerializer) { SharedHeapSerializer::dtor(this) }
}

pub static SharedHeapSerializer_VTABLE: rt::Const<(rt::VTable<SharedHeapSerializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapSerializer_vtable {
            destroy: SharedHeapSerializer::dtor,
            delete: |p0| unsafe {
                SharedHeapSerializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootsSerializer::VisitRootPointers(
                    p0 as *mut RootsSerializer,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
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
            Synchronize: |p0, p1| unsafe { RootsSerializer::Synchronize(p0 as *mut RootsSerializer, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
            SerializeDeferredObject: |p0, p1| unsafe {
                Serializer::SerializeDeferredObject(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            SerializeObjectImpl: |p0, p1, p2| unsafe {
                SharedHeapSerializer::SerializeObjectImpl(p0, rt::same_bytes(p1), p2)
            },
            MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
            SerializeSlicedStringsAsSequentialStrings: |p0| unsafe {
                Serializer::SerializeSlicedStringsAsSequentialStrings(p0 as *const Serializer)
            },
            trusted_serializer: SharedHeapSerializer::trusted_serializer,
            SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
                Serializer::SerializeTrustedExternalReference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

impl SharedHeapSerializer {
    #[inline]
    pub unsafe fn trusted_serializer(this: *mut Self) -> *mut TrustedSectionSerializer {
        &raw mut (*this).trusted_serializer_
    }
}
