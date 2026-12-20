// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/shared-heap-serializer.cc, src/snapshot/shared-heap-serializer.h

use std::ptr;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::numerics::safe_conversions::checked_cast_usize;
use crate::src::common::globals::{HeapObjectReferenceType, PtrComprCageBase};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, handle};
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
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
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

impl SharedHeapSerializer {
    #[inline]
    pub unsafe fn trusted_serializer(this: *mut Self) -> *mut TrustedSectionSerializer {
        &raw mut (*this).trusted_serializer
    }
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
    pub trusted_serializer: unsafe fn(*mut SharedHeapSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut SharedHeapSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for SharedHeapSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedHeapSerializer) { SharedHeapSerializer::destroy(this) }
}

pub static SHARED_HEAP_SERIALIZER_VTABLE: rt::Const<(rt::VTable<SharedHeapSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedHeapSerializerVtable {
            destroy: SharedHeapSerializer::destroy,
            delete: |p0| unsafe {
                SharedHeapSerializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootsSerializer::visit_root_pointers(
                    p0 as *mut RootsSerializer,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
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
            synchronize: |p0, p1| unsafe {
                RootsSerializer::synchronize(p0 as *mut RootsSerializer, SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Serializer::serialize_deferred_object(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                SharedHeapSerializer::serialize_object_impl(
                    p0,
                    rt::same_bytes(p1),
                    SerializerDeserializerSlotType::from_raw(p2),
                )
            },
            must_be_deferred: |p0, p1| unsafe {
                Serializer::must_be_deferred(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Serializer::serialize_sliced_strings_as_sequential_strings(p0 as *const Serializer)
            },
            trusted_serializer: SharedHeapSerializer::trusted_serializer,
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Serializer::serialize_trusted_external_reference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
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

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, flags: Flags<u32, u32, u32>) {
        RootsSerializer::construct(this as *mut RootsSerializer, isolate, flags, RootIndex::FIRST_STRONG_ROOT);
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_SERIALIZER_VTABLE);
        TrustedSectionSerializer::construct(&raw mut (*this).trusted_serializer, isolate, this as *mut Serializer);
        if Self::should_reconstruct_shared_heap_object_cache_for_testing(this) {
            Self::reconstruct_shared_heap_object_cache_for_testing(this);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(SHARED_HEAP_SERIALIZER_VTABLE);
        Serializer::output_statistics(this as *mut Serializer, c"SharedHeapSerializer".as_ptr());
        TrustedSectionSerializer::destroy(&raw mut (*this).trusted_serializer);
        RootsSerializer::destroy(this as *mut RootsSerializer);
    }

    /// Terminate the shared heap object cache with an undefined value and
    /// serialize the string table..
    pub unsafe fn finalize_serialization(this: *mut Self) {
        // This is called after serialization of the startup and context snapshots
        // which entries are added to the shared heap object cache. Terminate the
        // cache with an undefined.
        let mut undefined = TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(Serializer::isolate(this as *const Serializer))
                .undefined_value()
                .base
                .base
                .base,
        );
        RootVisitor::visit_root_pointer(
            this as *mut RootVisitor,
            Root::SharedHeapObjectCache,
            ptr::null(),
            FullObjectSlot::with_object(
                &raw mut undefined as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
        // When v8_flags.shared_string_table is true, all internalized and
        // internalizable-in-place strings are in the shared heap.
        Self::serialize_string_table(this, Isolate::string_table(Serializer::isolate(this as *const Serializer)));
        Serializer::serialize_deferred_objects(this as *mut Serializer);
        TrustedSectionSerializer::finish_section(&raw mut (*this).trusted_serializer);
        Serializer::finish_untrusted_section(this as *mut Serializer);
    }

    /// If |obj| can be serialized in the shared heap snapshot then add it to the
    /// shared heap object cache if not already present and emit a
    /// SharedHeapObjectCache bytecode into |sink|. Returns whether this was
    /// successful.
    pub unsafe fn serialize_using_shared_heap_object_cache(
        this: *mut Self,
        sink: *mut SnapshotByteSink,
        obj: Handle<HeapObject>,
    ) -> bool {
        if !Self::should_be_in_shared_heap_object_cache(obj.deref_heap_object()) {
            return false;
        }
        let cache_index = RootsSerializer::serialize_in_object_cache(this as *mut RootsSerializer, obj);
        // When testing deserialization of a snapshot from a live Isolate where there
        // is also a shared Isolate, the shared object cache needs to be extended
        // because the live isolate may have had new internalized strings that were
        // not present in the startup snapshot to be serialized.
        if Self::should_reconstruct_shared_heap_object_cache_for_testing(this) {
            let existing_cache = Isolate::shared_heap_object_cache(Isolate::shared_space_isolate(Serializer::isolate(
                this as *const Serializer,
            )));
            let existing_cache_size = vector::size(existing_cache);
            // This is strictly < because the existing cache contains the terminating
            // undefined value, which the reconstructed cache does not.
            rt::dcheck!(checked_cast_usize(cache_index) < existing_cache_size);
            if checked_cast_usize(cache_index) == existing_cache_size.wrapping_sub(1) {
                let roots = ReadOnlyRoots::from_isolate(Serializer::isolate(this as *const Serializer));
                // DCHECK(IsUndefined(existing_cache->back()));
                TaggedObject::assign(vector::back_mut(existing_cache), obj.deref_heap_object().base);
                vector::push_back(
                    existing_cache,
                    TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                );
            }
        }
        SnapshotByteSink::put(
            sink,
            SerializerDeserializer::SHARED_HEAP_OBJECT_CACHE,
            c"SharedHeapObjectCache".as_ptr(),
        );
        SnapshotByteSink::put_uint30(sink, cache_index as u32, c"shared_heap_object_cache_index".as_ptr());
        true
    }

    pub unsafe fn serialize_string_table(this: *mut Self, string_table: *mut StringTable) {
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

        SnapshotByteSink::put_uint30(
            &raw mut (*this).base.base.sink,
            StringTable::number_of_elements(string_table) as u32,
            c"String table number of elements".as_ptr(),
        );
        // Custom RootVisitor which walks the string table, but only serializes the
        // string entries. This is an inline class to be able to access the non-public
        // serialize_object method.
        let mut string_table_visitor = SharedHeapSerializerStringTableVisitor::new(this);
        StringTable::iterate_elements(
            Isolate::string_table(Serializer::isolate(this as *const Serializer)),
            &raw mut string_table_visitor as *mut RootVisitor,
        );
    }
}

/// Custom RootVisitor which walks the string table, but only serializes the
/// string entries. This is an inline class to be able to access the non-public
/// serialize_object method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapSerializerStringTableVisitor {
    pub base: RootVisitor,
    pub serializer: *mut SharedHeapSerializer,
}

impl SharedHeapSerializerStringTableVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(serializer: *mut SharedHeapSerializer) -> Self {
        let mut this = Self { base: RootVisitor::new(), serializer };
        this.base.vptr = rt::table!(SHARED_HEAP_SERIALIZER_STRING_TABLE_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        rt::dcheck!(matches!(root, Root::StringTable));
        let isolate = Serializer::isolate((*this).serializer as *const Serializer);
        let mut current = start;
        while current.base.base.lt(end.base.base) {
            let obj = current.base.load_with_cage_base(PtrComprCageBase::from_isolate(isolate));
            if is_heap_object(obj) {
                rt::dcheck!(is_internalized_string(obj));
                Serializer::serialize_object(
                    (*this).serializer as *mut Serializer,
                    handle::<HeapObject, TaggedHeapObject>(
                        cast::<HeapObject, Object, _, TaggedHeapObject>(obj),
                        isolate,
                    ),
                    SerializerDeserializerSlotType::AnySlot,
                );
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut current.base.base);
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
        destroy: SharedHeapSerializerStringTableVisitor::destroy,
        delete: |p0| unsafe {
            SharedHeapSerializerStringTableVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            SharedHeapSerializerStringTableVisitor::visit_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            SharedHeapSerializerStringTableVisitor::visit_compressed_root_pointers(
                p0,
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
    },
},));

impl SharedHeapSerializer {
    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        // Objects in the shared heap cannot depend on per-Isolate roots but can
        // depend on RO roots since sharing objects requires sharing the RO space.
        rt::dcheck!(
            Self::can_be_in_shared_old_space(obj.deref_heap_object())
                || ReadOnlyHeap::contains_heap_object(obj.deref_heap_object())
        );
        let raw = obj.deref_heap_object();
        if RootsSerializer::is_root_and_has_been_serialized(this as *const RootsSerializer, raw)
            && Serializer::serialize_root(this as *mut Serializer, raw)
        {
            return;
        }
        if Serializer::serialize_read_only_object_reference(
            this as *mut Serializer,
            obj.deref_heap_object(),
            &raw mut (*this).base.base.sink,
        ) {
            return;
        }
        let raw = obj.deref_heap_object();
        if Serializer::serialize_back_reference(this as *mut Serializer, raw) {
            return;
        }
        RootsSerializer::check_rehashability(this as *mut RootsSerializer, raw);
        rt::dcheck!(!ReadOnlyHeap::contains_heap_object(raw));
        rt::scoped!(
            SerializerObjectSerializer,
            object_serializer =
                SerializerObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.base.sink)
        );
        SerializerObjectSerializer::serialize(&raw mut object_serializer, slot_type);
    }

    pub unsafe fn should_reconstruct_shared_heap_object_cache_for_testing(this: *const Self) -> bool {
        // When the live Isolate being serialized is not a client Isolate, there's no
        // need to reconstruct the shared heap object cache because it is not actually
        // shared.
        Serializer::reconstruct_read_only_and_shared_object_caches_for_testing(this as *const Serializer)
            && Isolate::has_shared_space(Serializer::isolate(this as *const Serializer))
    }

    pub unsafe fn reconstruct_shared_heap_object_cache_for_testing(this: *mut Self) {
        let cache = Isolate::shared_heap_object_cache(Isolate::shared_space_isolate(Serializer::isolate(
            this as *const Serializer,
        )));
        // Don't reconstruct the final element, which is always undefined and marks
        // the end of the cache, since serializing the live Isolate may extend the
        // shared object cache.
        let mut i: usize = 0;
        let size = vector::size(cache);
        while i < size.wrapping_sub(1) {
            let obj = Handle::<HeapObject>::with_object_heap_object(
                cast::<HeapObject, Object, _, _>(*vector::at_mut(cache, i)),
                Serializer::isolate(this as *const Serializer),
            );
            rt::dcheck!(Self::should_be_in_shared_heap_object_cache(obj.deref_heap_object()));
            RootsSerializer::serialize_in_object_cache(this as *mut RootsSerializer, obj);
            // DCHECK_EQ(cache_index, i);
            i += 1;
        }
        // DCHECK(IsUndefined(cache->back()));
    }
}
