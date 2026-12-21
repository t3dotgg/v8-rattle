// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/trusted-section-serializer.cc, src/snapshot/trusted-section-serializer.h

use std::ptr;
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
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandleCircularQueue;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, handle};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::snapshot::serializer::{ObjectCacheIndexMap, Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    EncodedCppHeapPointer, EncodedExternalPointer, EncodedJSDispatchEntry, SerializerDeserializer,
    SerializerDeserializerSlotType,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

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
    pub untrusted_serializer: Ptr<Serializer>,
    pub exports: ObjectCacheIndexMap,
    pub export_queue: GlobalHandleCircularQueue,
    pub external_references:
        vector<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>,
    pub dispatch_entry_indices: UnorderedMapU32JSDispatchHandle,
    pub external_references_sink: SnapshotByteSink,
}

rt::derives!(TrustedSectionSerializer, base: Serializer);

impl TrustedSectionSerializer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.output_statistics(c"TrustedSectionSerializer".p());
        self.external_references_sink.destroy();
        self.dispatch_entry_indices.destroy_2();
        self.external_references.destroy();
        self.export_queue.destroy();
        self.exports.destroy();
        Serializer::destroy(self);
    }

    #[inline]
    pub unsafe fn external_references_payload(&self) -> Ptr<vector<u8, allocator<u8>>> {
        self.external_references_sink.data()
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
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const TrustedSectionSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut TrustedSectionSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut TrustedSectionSerializer, u32, ExternalPointerTag) -> bool,
}

pub static TRUSTED_SECTION_SERIALIZER_VTABLE: rt::Const<(rt::VTable<TrustedSectionSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrustedSectionSerializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Serializer).visit_root_pointers(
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
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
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
                let p_ = Ptr::new(p0 as *mut Serializer).trusted_serializer_mut();
                p_.raw()
            },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
            },
        },
    },));

impl TrustedSectionSerializer {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, untrusted_serializer: Ptr<Serializer>) {
        Serializer::construct(self, isolate, untrusted_serializer.flags);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRUSTED_SECTION_SERIALIZER_VTABLE));
        self.m().untrusted_serializer = untrusted_serializer;
        self.m().exports = ObjectCacheIndexMap::new(isolate.heap_mut());
        self.m().export_queue = GlobalHandleCircularQueue::new(isolate.heap_mut());
        self.m().external_references =
            vector::<DiscriminatedUnionExternalReferenceKind, allocator<DiscriminatedUnionExternalReferenceKind>>::new(
            );
        self.m().dispatch_entry_indices = UnorderedMapU32JSDispatchHandle::new();
        self.m().external_references_sink = SnapshotByteSink::new();
    }

    /// Returns the index of |obj| in the exports, adding it if it is new.
    pub unsafe fn export(&self, obj: TaggedHeapObject) -> u32 {
        sbxcheck!(outside_sandbox(obj.address()), c"OutsideSandbox(obj.address())");
        let mut index: i32 = 0;
        if !self.exports.lookup_or_insert(obj, index.p()) {
            self.export_queue.enqueue(obj);
        }
        checked_cast_u32_i32(index)
    }

    /// Adds an entry to the table of external references and returns its index.
    pub unsafe fn add_external_reference(
        &self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> u32 {
        self.external_references.emplace_back_with_arg::<EncodedExternalPointer, EncodedExternalPointer>({
            let mut v = rt::room!(EncodedExternalPointer);
            *v.index().m() = reference.index();
            *v.tag().m() = tag;
            v.is_api_reference = reference.is_from_api();
            v
        });
        checked_cast_u32_usize(self.external_references.size().wrapping_sub(1))
    }

    /// Adds an entry for a CppHeap pointer to |reference| and returns its index.
    pub unsafe fn add_cpp_heap_pointer(&self, reference: ExternalReferenceEncoderValue, tag: CppHeapPointerTag) -> u32 {
        self.external_references.emplace_back_with_arg::<EncodedCppHeapPointer, EncodedCppHeapPointer>({
            let mut v = rt::room!(EncodedCppHeapPointer);
            *v.index().m() = reference.index();
            *v.tag().m() = tag;
            v.is_api_reference = reference.is_from_api();
            v
        });
        checked_cast_u32_usize(self.external_references.size().wrapping_sub(1))
    }

    /// Returns the index of the dispatch entry |handle| in the table, adding it if
    /// it is new.
    pub unsafe fn add_js_dispatch_entry(&self, handle: JSDispatchHandle) -> u32 {
        let pair { first: it, second: inserted } = self
            .dispatch_entry_indices
            .try_emplace(handle.p(), Ptr::to(&mut checked_cast_u32_usize(self.external_references.size())));
        if inserted {
            let jdt = self.isolate().js_dispatch_table();
            let code = jdt.get_code(handle);
            sbxcheck!(code.is_builtin(), c"code->is_builtin()");
            self.external_references.emplace_back_with_arg::<EncodedJSDispatchEntry, EncodedJSDispatchEntry>({
                let mut v = rt::room!(EncodedJSDispatchEntry);
                *v.builtin().m() = checked_cast(code.builtin_id());
                *v.parameter_count().m() = jdt.get_parameter_count(handle);
                v.padding = [0; 3];
                v
            });
        }
        it.second
    }

    pub unsafe fn serialize_exports(&self) {
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c"Serializing trusted exports\n".p(), rt::va!());
        }
        // Serializing an export can add untrusted objects to the untrusted section,
        // and those can export more trusted objects. export() appends them to the
        // queue, so keep going until it is drained.
        while !self.export_queue.empty() {
            let _scope = rt::scoped(HandleScope::new(self.isolate()));
            let obj = handle::<_, Handle_2<HeapObject>>(self.export_queue.dequeue(), self.isolate());
            self.serialize_object(obj, SerializerDeserializerSlotType::AnySlot);
        }
        // DCHECK(deferred_objects_empty());
    }

    pub unsafe fn finish_section(&self) {
        rt::dcheck!(self.export_queue.empty());
        self.sink.put(SerializerDeserializer::SYNCHRONIZE, c"EndOfTrustedSection".p());
        // The external references are read before the untrusted section, so they
        // precede Payload() in the trusted section, which is padded as a whole.
        self.external_references_sink
            .put_uint30(checked_cast_u32_usize(self.external_references.size()), c"ExternalReferenceCount".p());
        self.external_references_sink.put_raw(
            self.external_references.data_mut().cast(),
            self.external_references.size().wrapping_mul(size_of::<DiscriminatedUnionExternalReferenceKind>()),
            c"ExternalReferences".p(),
        );
        self.optimize_back_references();
        self.pad(checked_cast_i32_usize(self.external_references_sink.position()));
    }

    /// Puts in-sandbox objects into the untrusted section and refers to them.
    pub unsafe fn serialize_untrusted_reference(&self, obj: Handle_2<HeapObject>) -> bool {
        if outside_sandbox(obj.address()) {
            return false;
        }
        if !self.untrusted_serializer.reference_map_contains(DirectHandle::from_handle(obj)) {
            self.untrusted_serializer.serialize_object(obj, SerializerDeserializerSlotType::AnySlot);
            self.untrusted_serializer.serialize_deferred_objects();
        }
        let reference = self.untrusted_serializer.reference_map().lookup_reference(obj.deref_heap_object());
        rt::dcheck!(!reference.is_null());
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding untrusted reference to: ".p(), rt::va!());
            short_print(obj.deref_heap_object().base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        if reference.is_attached_reference() {
            self.put_attached_reference(*reference);
        } else {
            self.sink.put(SerializerDeserializer::UNTRUSTED_REF, c"UntrustedRef".p());
            self.sink.put_uint30(reference.back_ref_index(), c"UntrustedRefIndex".p());
        }
        true
    }

    pub unsafe fn serialize_object_impl(&self, obj: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
        let raw = obj.deref_heap_object();
        if self.serialize_root(raw) {
            return;
        }
        if self.serialize_read_only_object_reference(raw, self.sink.p()) {
            return;
        }
        if self.serialize_untrusted_reference(obj) {
            return;
        }
        if self.serialize_back_reference(raw) {
            return;
        }
        rt::scoped!(
            SerializerObjectSerializer,
            serializer = SerializerObjectSerializer::new(self.p().cast(), obj, self.sink.p())
        );
        serializer.serialize(slot_type);
    }
}
