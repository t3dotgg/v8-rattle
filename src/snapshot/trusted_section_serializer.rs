// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/trusted-section-serializer.cc, src/snapshot/trusted-section-serializer.h

use crate::imports::stdout;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::lib::memory::allocator;
use crate::lib::unordered_map::UnorderedMapU32JSDispatchHandle;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
use crate::src::base::numerics::safe_conversions::{
    checked_cast, checked_cast_i32_usize, checked_cast_u32_i32, checked_cast_u32_usize,
};
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoderValue;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::copies::base::template_utils::{INDEX_OF_TYPE_V, INDEX_OF_TYPE_V_2, INDEX_OF_TYPE_V_3};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandleCircularQueue;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::snapshot::references::SerializerReferenceMap;
use crate::src::snapshot::serializer::{ObjectCacheIndexMap, Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    EncodedCppHeapPointer, EncodedExternalPointer, EncodedJSDispatchEntry, SerializerDeserializer,
    SerializerDeserializerSlotType,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::utils::utils::print_f;

/// Serializes the trusted section of a snapshot that is split in two:
/// - The untrusted section holds the objects inside the sandbox. It is written
///   by |untrusted_serializer| and deserialized in a mode that can't write
///   outside the sandbox. It refers to the trusted section only by index, see
///   Export, add_external_reference, add_cpp_heap_pointer and add_js_dispatch_entry.
/// - The trusted section holds the objects outside the sandbox and the table of
///   external references, CppHeap pointers and JS dispatch entries. It is
///   written by this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSectionSerializer {
    pub base: Serializer,
    pub untrusted_serializer: *mut Serializer,
    pub exports: ObjectCacheIndexMap,
    pub export_queue: GlobalHandleCircularQueue,
    pub external_references:
        vector<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>,
    pub dispatch_entry_indices: UnorderedMapU32JSDispatchHandle,
    pub external_references_sink: SnapshotByteSink,
}

impl TrustedSectionSerializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Serializer::output_statistics(this as *mut Serializer, c"TrustedSectionSerializer".as_ptr());
        SnapshotByteSink::destroy(&raw mut (*this).external_references_sink);
        UnorderedMapU32JSDispatchHandle::destroy(&raw mut (*this).dispatch_entry_indices);
        vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::destroy(
            &raw mut (*this).external_references,
        );
        GlobalHandleCircularQueue::destroy(&raw mut (*this).export_queue);
        ObjectCacheIndexMap::destroy(&raw mut (*this).exports);
        Serializer::destroy(this as *mut Serializer);
    }

    #[inline]
    pub unsafe fn external_references_payload(this: *const Self) -> *const vector<u8, allocator<u8>> {
        SnapshotByteSink::data(&raw const (*this).external_references_sink)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSectionSerializerVtable {
    pub destroy: unsafe fn(*mut TrustedSectionSerializer),
    pub delete: unsafe fn(*mut TrustedSectionSerializer),
    pub visit_root_pointers: unsafe fn(*mut TrustedSectionSerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut TrustedSectionSerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut TrustedSectionSerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut TrustedSectionSerializer, usize, usize),
    pub synchronize: unsafe fn(*mut TrustedSectionSerializer, u32),
    pub collector: unsafe fn(*const TrustedSectionSerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut TrustedSectionSerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut TrustedSectionSerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut TrustedSectionSerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const TrustedSectionSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut TrustedSectionSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut TrustedSectionSerializer, u32, ExternalPointerTag) -> bool,
}

pub static TRUSTED_SECTION_SERIALIZER_VTABLE: rt::Const<(rt::VTable<TrustedSectionSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrustedSectionSerializerVtable {
            destroy: TrustedSectionSerializer::destroy,
            delete: |p0| unsafe {
                TrustedSectionSerializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Serializer::visit_root_pointers(
                    p0 as *mut Serializer,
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
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Serializer::serialize_deferred_object(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                TrustedSectionSerializer::serialize_object_impl(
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
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer_mut(p0 as *mut Serializer) },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Serializer::serialize_trusted_external_reference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

impl TrustedSectionSerializer {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, untrusted_serializer: *mut Serializer) {
        Serializer::construct(this as *mut Serializer, isolate, (*untrusted_serializer).flags);
        *(this as *mut *const rt::Table) = rt::table!(TRUSTED_SECTION_SERIALIZER_VTABLE);
        (*this).untrusted_serializer = untrusted_serializer;
        (*this).exports = ObjectCacheIndexMap::new(Isolate::heap_mut(isolate));
        (*this).export_queue = GlobalHandleCircularQueue::new(Isolate::heap_mut(isolate));
        (*this).external_references =
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::new(
            );
        (*this).dispatch_entry_indices = UnorderedMapU32JSDispatchHandle::new();
        (*this).external_references_sink = SnapshotByteSink::new();
    }

    /// Returns the index of |obj| in the exports, adding it if it is new.
    pub unsafe fn export(this: *mut Self, obj: TaggedHeapObject) -> u32 {
        sbxcheck!(outside_sandbox(obj.address()), c"OutsideSandbox(obj.address())");
        let mut index: i32 = 0;
        if !ObjectCacheIndexMap::lookup_or_insert(&raw mut (*this).exports, obj, &raw mut index) {
            GlobalHandleCircularQueue::enqueue(&raw mut (*this).export_queue, obj);
        }
        checked_cast_u32_i32(index)
    }

    /// Adds an entry to the table of external references and returns its index.
    pub unsafe fn add_external_reference(
        this: *mut Self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> u32 {
        vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::emplace_back_move_2::<EncodedExternalPointer, { INDEX_OF_TYPE_V_2 }>(&raw mut (*this).external_references, {
            let mut v = rt::room!(EncodedExternalPointer);
            *v.index() = reference.index();
            *v.tag() = tag;
            v.is_api_reference = reference.is_from_api();
            v
        });
        checked_cast_u32_usize(vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::size(&raw const (*this).external_references).wrapping_sub(1))
    }

    /// Adds an entry for a CppHeap pointer to |reference| and returns its index.
    pub unsafe fn add_cpp_heap_pointer(
        this: *mut Self,
        reference: ExternalReferenceEncoderValue,
        tag: CppHeapPointerTag,
    ) -> u32 {
        vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::emplace_back_move_2::<EncodedCppHeapPointer, { INDEX_OF_TYPE_V }>(&raw mut (*this).external_references, {
            let mut v = rt::room!(EncodedCppHeapPointer);
            *v.index() = reference.index();
            *v.tag() = tag;
            v.is_api_reference = reference.is_from_api();
            v
        });
        checked_cast_u32_usize(vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::size(&raw const (*this).external_references).wrapping_sub(1))
    }

    /// Returns the index of the dispatch entry |handle| in the table, adding it if
    /// it is new.
    pub unsafe fn add_js_dispatch_entry(this: *mut Self, handle: JSDispatchHandle) -> u32 {
        let pair { first: it, second: inserted } = UnorderedMapU32JSDispatchHandle::try_emplace(
            &raw mut (*this).dispatch_entry_indices,
            &raw const handle,
            &mut checked_cast_u32_usize(vector::<
                DiscriminatedUnionExternalReferenceKind,
                allocator<DiscriminatedUnionExternalReferenceKind>,
            >::size(&raw const (*this).external_references)),
        );
        if inserted {
            let jdt = Isolate::js_dispatch_table(Serializer::isolate(this as *const Serializer));
            let code = JSDispatchTable::get_code(jdt, handle);
            sbxcheck!(Code::is_builtin(code.arrow()), c"code->is_builtin()");
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::emplace_back_move_2::<EncodedJSDispatchEntry, { INDEX_OF_TYPE_V_3 }>(&raw mut (*this).external_references, {
                let mut v = rt::room!(EncodedJSDispatchEntry);
                *v.builtin() = checked_cast(Code::builtin_id(code.arrow()));
                *v.parameter_count() = JSDispatchTable::get_parameter_count(jdt, handle);
                v.padding = [0; 3];
                v
            });
        }
        (*it.arrow()).second
    }

    pub unsafe fn serialize_exports(this: *mut Self) {
        if V8_FLAGS.trace_serializer.to_bool() {
            print_f(c"Serializing trusted exports\n".as_ptr(), rt::va!());
        }
        // Serializing an export can add untrusted objects to the untrusted section,
        // and those can export more trusted objects. export() appends them to the
        // queue, so keep going until it is drained.
        while !GlobalHandleCircularQueue::empty(&raw const (*this).export_queue) {
            let _scope = rt::scoped(HandleScope::new(Serializer::isolate(this as *const Serializer)));
            let obj = handle::<TaggedHeapObject, HeapObject>(
                GlobalHandleCircularQueue::dequeue(&raw mut (*this).export_queue),
                Serializer::isolate(this as *const Serializer),
            );
            Serializer::serialize_object(this as *mut Serializer, obj, SerializerDeserializerSlotType::AnySlot);
        }
    }

    pub unsafe fn finish_section(this: *mut Self) {
        SnapshotByteSink::put(
            &raw mut (*this).base.sink,
            SerializerDeserializer::SYNCHRONIZE,
            c"EndOfTrustedSection".as_ptr(),
        );
        // The external references are read before the untrusted section, so they
        // precede Payload() in the trusted section, which is padded as a whole.
        SnapshotByteSink::put_uint30(
            &raw mut (*this).external_references_sink,
            checked_cast_u32_usize(vector::<
                DiscriminatedUnionExternalReferenceKind,
                allocator<DiscriminatedUnionExternalReferenceKind>,
            >::size(&raw const (*this).external_references)),
            c"ExternalReferenceCount".as_ptr(),
        );
        SnapshotByteSink::put_raw(&raw mut (*this).external_references_sink, vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::data_mut(&raw mut (*this).external_references) as *const u8, vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::size(&raw const (*this).external_references).wrapping_mul(size_of::<DiscriminatedUnionExternalReferenceKind>()), c"ExternalReferences".as_ptr());
        Serializer::optimize_back_references(this as *mut Serializer);
        Serializer::pad(
            this as *mut Serializer,
            checked_cast_i32_usize(SnapshotByteSink::position(&raw const (*this).external_references_sink)),
        );
    }

    /// Puts in-sandbox objects into the untrusted section and refers to them.
    pub unsafe fn serialize_untrusted_reference(this: *mut Self, obj: Handle<HeapObject>) -> bool {
        if outside_sandbox(HeapObject::address(obj.arrow_heap_object().arrow())) {
            return false;
        }
        if !Serializer::reference_map_contains(
            (*this).untrusted_serializer,
            DirectHandle::<HeapObject>::from_handle(obj),
        ) {
            Serializer::serialize_object((*this).untrusted_serializer, obj, SerializerDeserializerSlotType::AnySlot);
            Serializer::serialize_deferred_objects((*this).untrusted_serializer);
        }
        let reference = SerializerReferenceMap::lookup_reference(
            Serializer::reference_map((*this).untrusted_serializer),
            obj.deref_heap_object(),
        );
        if V8_FLAGS.trace_serializer.to_bool() {
            print_f(c" Encoding untrusted reference to: ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(obj.deref_heap_object().base, *stdout.p());
            print_f(c"\n".as_ptr(), rt::va!());
        }
        if (*reference).is_attached_reference() {
            Serializer::put_attached_reference(this as *mut Serializer, *reference);
        } else {
            SnapshotByteSink::put(
                &raw mut (*this).base.sink,
                SerializerDeserializer::UNTRUSTED_REF,
                c"UntrustedRef".as_ptr(),
            );
            SnapshotByteSink::put_uint30(
                &raw mut (*this).base.sink,
                (*reference).back_ref_index(),
                c"UntrustedRefIndex".as_ptr(),
            );
        }
        true
    }

    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        let raw = obj.deref_heap_object();
        if Serializer::serialize_root(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::serialize_read_only_object_reference(this as *mut Serializer, raw, &raw mut (*this).base.sink) {
            return;
        }
        if Self::serialize_untrusted_reference(this, obj) {
            return;
        }
        if Serializer::serialize_back_reference(this as *mut Serializer, raw) {
            return;
        }
        rt::scoped!(
            SerializerObjectSerializer,
            serializer = SerializerObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.sink)
        );
        SerializerObjectSerializer::serialize(&raw mut serializer, slot_type);
    }
}
