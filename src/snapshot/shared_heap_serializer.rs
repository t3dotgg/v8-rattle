// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-serializer.cc, src/snapshot/shared-heap-serializer.h

use std::ptr;
use crate::include::v8_internal::ExternalPointerTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::numerics::safe_conversions::checked_cast_usize;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_2, handle};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::OffHeapObjectSlot;
use crate::src::objects::heap_object::{HeapObject, is_internalized_string_heap_object, is_string_heap_object};
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_U32, SlotBase};
use crate::src::objects::string::String;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_internalized_string};

/// SharedHeapSerializer serializes objects that should be in the shared heap in
/// the shared Isolate during startup. Currently the shared heap is only in use
/// behind flags (e.g. --shared-string-table). When it is not in use, its
/// contents are deserialized into each Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializer {
    pub base: RootsSerializer,
    pub trusted_serializer: TrustedSectionSerializer,
}

rt::derives!(SharedHeapSerializer, base: RootsSerializer);

impl SharedHeapSerializer {
    #[inline]
    pub unsafe fn trusted_serializer(&self) -> Ptr<TrustedSectionSerializer> { self.trusted_serializer.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializerVtable {
    pub destroy: unsafe fn(*mut SharedHeapSerializer),
    pub delete: unsafe fn(*mut SharedHeapSerializer),
    pub visit_root_pointers: unsafe fn(*mut SharedHeapSerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut SharedHeapSerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut SharedHeapSerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut SharedHeapSerializer, usize, usize),
    pub synchronize: unsafe fn(*mut SharedHeapSerializer, u32),
    pub collector: unsafe fn(*const SharedHeapSerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut SharedHeapSerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut SharedHeapSerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut SharedHeapSerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const SharedHeapSerializer) -> bool,
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const SharedHeapSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut SharedHeapSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut SharedHeapSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for SharedHeapSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedHeapSerializer) { SharedHeapSerializer::destroy(&*this) }
}

pub static SHARED_HEAP_SERIALIZER_VTABLE: rt::Const<(rt::VTable<SharedHeapSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedHeapSerializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootsSerializer).visit_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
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
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootsSerializer).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_deferred_object(rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                (*p0).serialize_object_impl(rt::same_bytes(p1), SerializerDeserializerSlotType::from_raw(p2))
            },
            must_be_deferred: |p0, p1| unsafe { Ptr::new(p0 as *mut Serializer).must_be_deferred(rt::same_bytes(p1)) },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_sliced_strings_as_sequential_strings()
            },
            serialize_read_only_pointers_as_raw_data: |p0| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_read_only_pointers_as_raw_data()
            },
            trusted_serializer: |p0| unsafe {
                let p_ = (*p0).trusted_serializer();
                p_.raw()
            },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
            },
        },
    },));

impl SharedHeapSerializer {
    pub unsafe fn can_be_in_shared_old_space(obj: TaggedHeapObject) -> bool {
        if ReadOnlyHeap::contains_heap_object(obj) {
            return false;
        }
        if is_string_heap_object(obj) {
            return is_internalized_string_heap_object(obj)
                || String::is_in_place_internalizable(cast::<String, HeapObject, _, _>(obj));
        }
        false
    }

    pub unsafe fn should_be_in_shared_heap_object_cache(obj: TaggedHeapObject) -> bool {
        // To keep the shared heap object cache lean, only include objects that should
        // not be duplicated. Currently, that is only internalized strings. In-place
        // internalizable strings will still be allocated in the shared heap by the
        // deserializer, but do not need to be kept alive forever in the cache.
        if Self::can_be_in_shared_old_space(obj) {
            if is_internalized_string_heap_object(obj) {
                return true;
            }
        }
        false
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, flags: Flags<u32, u32, u32>) {
        RootsSerializer::construct(self, isolate, flags, RootIndex::FIRST_STRONG_ROOT);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_HEAP_SERIALIZER_VTABLE));
        self.trusted_serializer.construct(isolate, self.p().cast());
        if self.should_reconstruct_shared_heap_object_cache_for_testing() {
            self.reconstruct_shared_heap_object_cache_for_testing();
        }
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_HEAP_SERIALIZER_VTABLE));
        self.output_statistics(c"SharedHeapSerializer".p());
        self.trusted_serializer.destroy();
        RootsSerializer::destroy(self);
    }

    /// Terminate the shared heap object cache with an undefined value and
    /// serialize the string table..
    pub unsafe fn finalize_serialization(&self) {
        // This is called after serialization of the startup and context snapshots
        // which entries are added to the shared heap object cache. Terminate the
        // cache with an undefined.
        let mut undefined = TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
        );
        self.visit_root_pointer(
            Root::SharedHeapObjectCache,
            Ptr::null(),
            FullObjectSlot::with_object(undefined.p().cast()),
        );
        // When v8_flags.shared_string_table is true, all internalized and
        // internalizable-in-place strings are in the shared heap.
        self.serialize_string_table(self.isolate().string_table());
        self.serialize_deferred_objects();
        self.trusted_serializer.finish_section();
        self.finish_untrusted_section();
    }

    /// If |obj| can be serialized in the shared heap snapshot then add it to the
    /// shared heap object cache if not already present and emit a
    /// SharedHeapObjectCache bytecode into |sink|. Returns whether this was
    /// successful.
    pub unsafe fn serialize_using_shared_heap_object_cache(
        &self,
        sink: Ptr<SnapshotByteSink>,
        obj: Handle_2<HeapObject>,
    ) -> bool {
        if !Self::should_be_in_shared_heap_object_cache(obj.deref_heap_object()) {
            return false;
        }
        let cache_index = self.serialize_in_object_cache(obj);
        // When testing deserialization of a snapshot from a live Isolate where there
        // is also a shared Isolate, the shared object cache needs to be extended
        // because the live isolate may have had new internalized strings that were
        // not present in the startup snapshot to be serialized.
        if self.should_reconstruct_shared_heap_object_cache_for_testing() {
            let existing_cache = self.isolate().shared_space_isolate().shared_heap_object_cache();
            let existing_cache_size = existing_cache.size();
            // This is strictly < because the existing cache contains the terminating
            // undefined value, which the reconstructed cache does not.
            rt::dcheck!(checked_cast_usize(cache_index) < existing_cache_size);
            if checked_cast_usize(cache_index) == existing_cache_size.wrapping_sub(1) {
                let roots = ReadOnlyRoots::from_isolate(self.isolate());
                // DCHECK(IsUndefined(existing_cache->back()));
                existing_cache.back_mut().assign(obj.deref_heap_object().base);
                existing_cache.push_back_move(TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
            }
        }
        sink.put(SerializerDeserializer::SHARED_HEAP_OBJECT_CACHE, c"SharedHeapObjectCache".p());
        sink.put_uint30(cache_index as u32, c"shared_heap_object_cache_index".p());
        true
    }

    pub unsafe fn serialize_string_table(&self, string_table: Ptr<StringTable>) {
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

        self.sink.put_uint30(string_table.number_of_elements() as u32, c"String table number of elements".p());
        // Custom RootVisitor which walks the string table, but only serializes the
        // string entries. This is an inline class to be able to access the non-public
        // serialize_object method.
        let mut string_table_visitor = SharedHeapSerializerStringTableVisitor::new(self.p());
        self.isolate().string_table().iterate_elements(string_table_visitor.p().cast());
    }
}

/// Custom RootVisitor which walks the string table, but only serializes the
/// string entries. This is an inline class to be able to access the non-public
/// serialize_object method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializerStringTableVisitor {
    pub base: RootVisitor,
    pub serializer: Ptr<SharedHeapSerializer>,
}

rt::derives!(SharedHeapSerializerStringTableVisitor, base: RootVisitor);

impl SharedHeapSerializerStringTableVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(serializer: Ptr<SharedHeapSerializer>) -> Self {
        let mut this = Self { base: RootVisitor::new(), serializer };
        this.vptr = Ptr::new(rt::table!(SHARED_HEAP_SERIALIZER_STRING_TABLE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        rt::dcheck!(matches!(root, Root::StringTable));
        let isolate = self.serializer.isolate();
        let current = start;
        while current.base.base.lt(end.base.base) {
            let obj = current.base.load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
            if is_heap_object(obj) {
                rt::dcheck!(is_internalized_string(obj));
                self.serializer.serialize_object(
                    handle(cast::<HeapObject, Object, _, TaggedHeapObject>(obj), isolate),
                    SerializerDeserializerSlotType::AnySlot,
                );
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::inc::<{ SLOT_DATA_SIZE_U32 }>(&current);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializerStringTableVisitorVtable {
    pub destroy: unsafe fn(*mut SharedHeapSerializerStringTableVisitor),
    pub delete: unsafe fn(*mut SharedHeapSerializerStringTableVisitor),
    pub visit_root_pointers: unsafe fn(*mut SharedHeapSerializerStringTableVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut SharedHeapSerializerStringTableVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers:
        unsafe fn(*mut SharedHeapSerializerStringTableVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut SharedHeapSerializerStringTableVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut SharedHeapSerializerStringTableVisitor, u32),
    pub collector: unsafe fn(*const SharedHeapSerializerStringTableVisitor) -> i32,
}

pub static SHARED_HEAP_SERIALIZER_STRING_TABLE_VISITOR_VTABLE: rt::Const<(
    rt::VTable<SharedHeapSerializerStringTableVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedHeapSerializerStringTableVisitorVtable {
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
            (*p0).visit_compressed_root_pointers(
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
    },
},));

impl SharedHeapSerializer {
    pub unsafe fn serialize_object_impl(&self, obj: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
        // Objects in the shared heap cannot depend on per-Isolate roots but can
        // depend on RO roots since sharing objects requires sharing the RO space.
        rt::dcheck!(
            Self::can_be_in_shared_old_space(obj.deref_heap_object())
                || ReadOnlyHeap::contains_heap_object(obj.deref_heap_object())
        );
        let raw = obj.deref_heap_object();
        if self.is_root_and_has_been_serialized(raw) && self.serialize_root(raw) {
            return;
        }
        if self.serialize_read_only_object_reference(obj.deref_heap_object(), self.sink.p()) {
            return;
        }
        let raw = obj.deref_heap_object();
        if self.serialize_back_reference(raw) {
            return;
        }
        self.check_rehashability(raw);
        rt::dcheck!(!ReadOnlyHeap::contains_heap_object(raw));
        rt::scoped!(
            SerializerObjectSerializer,
            object_serializer = SerializerObjectSerializer::new(self.p().cast(), obj, self.sink.p())
        );
        object_serializer.serialize(slot_type);
    }

    pub unsafe fn should_reconstruct_shared_heap_object_cache_for_testing(&self) -> bool {
        // When the live Isolate being serialized is not a client Isolate, there's no
        // need to reconstruct the shared heap object cache because it is not actually
        // shared.
        self.reconstruct_read_only_and_shared_object_caches_for_testing() && self.isolate().has_shared_space()
    }

    pub unsafe fn reconstruct_shared_heap_object_cache_for_testing(&self) {
        let cache = self.isolate().shared_space_isolate().shared_heap_object_cache();
        // Don't reconstruct the final element, which is always undefined and marks
        // the end of the cache, since serializing the live Isolate may extend the
        // shared object cache.
        let mut i: usize = 0;
        let size = cache.size();
        while i < size.wrapping_sub(1) {
            let obj = Handle_2::<HeapObject>::with_object_heap_object(
                cast::<HeapObject, Object, _, _>(*cache.at_mut(i)),
                self.isolate(),
            );
            rt::dcheck!(Self::should_be_in_shared_heap_object_cache(obj.deref_heap_object()));
            self.serialize_in_object_cache(obj);
            // DCHECK_EQ(cache_index, i);
            i += 1;
        }
        // DCHECK(IsUndefined(cache->back()));
    }
}
