// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/trusted-section-serializer.cc, src/snapshot/trusted-section-serializer.h

use crate::imports::stdout;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::lib::__hash_table::__hash_iterator_ffdf;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::__vector::vector::{vector_1b58, vector_JsType};
use crate::lib::unordered_map::{__hash_map_iterator, unordered_map_JSDispatchHandle_u32};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::{
    checked_cast, checked_cast_i32_CheckOnFailure_usize, checked_cast_u32_CheckOnFailure_i32,
    checked_cast_u32_CheckOnFailure_usize,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::template_utils::{base_index_of_type_v_60a18, base_index_of_type_v_6f184, base_index_of_type_v_9d5de};
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder_Value;
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandleCircularQueue_HeapObject;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle_HeapObject};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::snapshot::references::SerializerReferenceMap;
use crate::src::snapshot::serializer::{ObjectCacheIndexMap, Serializer, Serializer_ObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_EncodedCppHeapPointer,
    SerializerDeserializer_EncodedExternalPointer, SerializerDeserializer_EncodedJSDispatchEntry,
    SerializerDeserializer_SlotType, serializer_deserializer_slot_type,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::utils::utils::PrintF;

impl TrustedSectionSerializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, untrusted_serializer: *mut Serializer) {
        Serializer::ctor(this as *mut Serializer, isolate, (*untrusted_serializer).flags_);
        *(this as *mut *const rt::Table) = &raw const TrustedSectionSerializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).untrusted_serializer_ = untrusted_serializer;
        (*this).exports_ = ObjectCacheIndexMap::new(Isolate::heap(isolate));
        (*this).export_queue_ = GlobalHandleCircularQueue_HeapObject::new(Isolate::heap(isolate));
        (*this).external_references_ = vector_1b58::new();
        (*this).dispatch_entry_indices_ = unordered_map_JSDispatchHandle_u32::new();
        (*this).external_references_sink_ = SnapshotByteSink::new();
    }

    /// Returns the index of |obj| in the exports, adding it if it is new.
    pub unsafe fn Export(this: *mut Self, obj: Tagged_HeapObject) -> u32 {
        rt::check!(OutsideSandbox(obj.address()), V8_Fatal, c"OutsideSandbox(obj.address())");
        let mut index: i32 = 0;
        if !ObjectCacheIndexMap::LookupOrInsert(&raw mut (*this).exports_, obj, &raw mut index) {
            GlobalHandleCircularQueue_HeapObject::Enqueue(&raw mut (*this).export_queue_, obj);
        }
        checked_cast_u32_CheckOnFailure_i32(index)
    }

    /// Adds an entry to the table of external references and returns its index.
    pub unsafe fn AddExternalReference(
        this: *mut Self,
        reference: ExternalReferenceEncoder_Value,
        tag: ExternalPointerTag,
    ) -> u32 {
        vector_1b58::__Cr_emplace_back_T_1091_6089d::<
            SerializerDeserializer_EncodedExternalPointer,
            { base_index_of_type_v_9d5de },
        >(&raw mut (*this).external_references_, {
            let mut v_1 = rt::room!(SerializerDeserializer_EncodedExternalPointer);
            *v_1.index() = reference.index();
            *v_1.tag() = tag;
            v_1.is_api_reference = reference.is_from_api();
            v_1
        });
        checked_cast_u32_CheckOnFailure_usize(
            vector_1b58::size(&raw const (*this).external_references_).wrapping_sub(1),
        )
    }

    /// Adds an entry for a CppHeap pointer to |reference| and returns its index.
    pub unsafe fn AddCppHeapPointer(
        this: *mut Self,
        reference: ExternalReferenceEncoder_Value,
        tag: CppHeapPointerTag,
    ) -> u32 {
        vector_1b58::__Cr_emplace_back_T_1091_6089d::<
            SerializerDeserializer_EncodedCppHeapPointer,
            { base_index_of_type_v_60a18 },
        >(&raw mut (*this).external_references_, {
            let mut v_1 = rt::room!(SerializerDeserializer_EncodedCppHeapPointer);
            *v_1.index() = reference.index();
            *v_1.tag() = tag;
            v_1.is_api_reference = reference.is_from_api();
            v_1
        });
        checked_cast_u32_CheckOnFailure_usize(
            vector_1b58::size(&raw const (*this).external_references_).wrapping_sub(1),
        )
    }

    /// Returns the index of the dispatch entry |handle| in the table, adding it if
    /// it is new.
    pub unsafe fn AddJSDispatchEntry(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u32 {
        let mut parts = unordered_map_JSDispatchHandle_u32::try_emplace_u32(
            &raw mut (*this).dispatch_entry_indices_,
            &raw const handle,
            &mut checked_cast_u32_CheckOnFailure_usize(vector_1b58::size(&raw const (*this).external_references_)),
        );
        let it = __Cr_get_T_610_8d36b::<__hash_map_iterator<__hash_iterator_ffdf>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<__hash_map_iterator<__hash_iterator_ffdf>, bool>(&raw mut parts);
        if *inserted {
            let jdt = Isolate::js_dispatch_table(Serializer::isolate(this as *const Serializer));
            let code = JSDispatchTable::GetCode(jdt, handle);
            rt::check!(Code::is_builtin(code.op_arrow()), V8_Fatal, c"code->is_builtin()");
            vector_1b58::__Cr_emplace_back_T_1091_6089d::<
                SerializerDeserializer_EncodedJSDispatchEntry,
                { base_index_of_type_v_6f184 },
            >(&raw mut (*this).external_references_, {
                let mut v_1 = rt::room!(SerializerDeserializer_EncodedJSDispatchEntry);
                *v_1.builtin() = checked_cast(Code::builtin_id(code.op_arrow()));
                *v_1.parameter_count() = JSDispatchTable::GetParameterCount(jdt, handle);
                v_1.padding = [0; 3];
                v_1
            });
        }
        (*(*it).op_arrow()).second
    }

    pub unsafe fn SerializeExports(this: *mut Self) {
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c"Serializing trusted exports\n".as_ptr(), rt::va!());
        }
        // Serializing an export can add untrusted objects to the untrusted section,
        // and those can export more trusted objects. Export() appends them to the
        // queue, so keep going until it is drained.
        while !GlobalHandleCircularQueue_HeapObject::empty(&raw const (*this).export_queue_) {
            let _scope = rt::scoped(HandleScope::new(Serializer::isolate(this as *const Serializer)));
            let obj = handle_HeapObject(
                GlobalHandleCircularQueue_HeapObject::Dequeue(&raw mut (*this).export_queue_),
                Serializer::isolate(this as *const Serializer),
            );
            Serializer::SerializeObject(this as *mut Serializer, obj, serializer_deserializer_slot_type::kAnySlot);
        }
    }

    pub unsafe fn FinishSection(this: *mut Self) {
        SnapshotByteSink::Put(
            &raw mut (*this).base.sink_,
            SerializerDeserializer::kSynchronize,
            c"EndOfTrustedSection".as_ptr(),
        );
        // The external references are read before the untrusted section, so they
        // precede Payload() in the trusted section, which is padded as a whole.
        SnapshotByteSink::PutUint30(
            &raw mut (*this).external_references_sink_,
            checked_cast_u32_CheckOnFailure_usize(vector_1b58::size(&raw const (*this).external_references_)),
            c"ExternalReferenceCount".as_ptr(),
        );
        SnapshotByteSink::PutRaw(
            &raw mut (*this).external_references_sink_,
            vector_1b58::data(&raw mut (*this).external_references_) as *const u8,
            vector_1b58::size(&raw const (*this).external_references_)
                .wrapping_mul(size_of::<DiscriminatedUnion_f0d8>()),
            c"ExternalReferences".as_ptr(),
        );
        Serializer::OptimizeBackReferences(this as *mut Serializer);
        Serializer::Pad(
            this as *mut Serializer,
            checked_cast_i32_CheckOnFailure_usize(SnapshotByteSink::Position(
                &raw const (*this).external_references_sink_,
            )),
        );
    }

    /// Puts in-sandbox objects into the untrusted section and refers to them.
    pub unsafe fn SerializeUntrustedReference(this: *mut Self, obj: Handle<HeapObject>) -> bool {
        if OutsideSandbox(HeapObject::address(obj.internal_op_arrow_const_3ce6b().op_arrow())) {
            return false;
        }
        if !Serializer::ReferenceMapContains(
            (*this).untrusted_serializer_,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(obj),
        ) {
            Serializer::SerializeObject(
                (*this).untrusted_serializer_,
                obj,
                serializer_deserializer_slot_type::kAnySlot,
            );
            Serializer::SerializeDeferredObjects((*this).untrusted_serializer_);
        }
        let reference = SerializerReferenceMap::LookupReference(
            Serializer::reference_map((*this).untrusted_serializer_),
            obj.internal_op_deref_const_34859(),
        );
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c" Encoding untrusted reference to: ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(obj.internal_op_deref_const_34859().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        if (*reference).is_attached_reference() {
            Serializer::PutAttachedReference(this as *mut Serializer, *reference);
        } else {
            SnapshotByteSink::Put(
                &raw mut (*this).base.sink_,
                SerializerDeserializer::kUntrustedRef,
                c"UntrustedRef".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).base.sink_,
                (*reference).back_ref_index(),
                c"UntrustedRefIndex".as_ptr(),
            );
        }
        true
    }

    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        let raw = obj.internal_op_deref_const_34859();
        if Serializer::SerializeRoot(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::SerializeReadOnlyObjectReference(this as *mut Serializer, raw, &raw mut (*this).base.sink_) {
            return;
        }
        if Self::SerializeUntrustedReference(this, obj) {
            return;
        }
        if Serializer::SerializeBackReference(this as *mut Serializer, raw) {
            return;
        }
        let mut serializer =
            Serializer_ObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.sink_);
        let _serializer = rt::guard(&raw mut serializer);
        Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
    }
}

/// Serializes the trusted section of a snapshot that is split in two:
/// - The untrusted section holds the objects inside the sandbox. It is written
///   by |untrusted_serializer| and deserialized in a mode that can't write
///   outside the sandbox. It refers to the trusted section only by index, see
///   Export, AddExternalReference, AddCppHeapPointer and AddJSDispatchEntry.
/// - The trusted section holds the objects outside the sandbox and the table of
///   external references, CppHeap pointers and JS dispatch entries. It is
///   written by this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSectionSerializer {
    pub base: Serializer,
    pub untrusted_serializer_: *mut Serializer,
    pub exports_: ObjectCacheIndexMap,
    pub export_queue_: GlobalHandleCircularQueue_HeapObject,
    pub external_references_: vector_1b58,
    pub dispatch_entry_indices_: unordered_map_JSDispatchHandle_u32,
    pub external_references_sink_: SnapshotByteSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSectionSerializer_vtable {
    pub destroy: unsafe fn(*mut TrustedSectionSerializer),
    pub delete: unsafe fn(*mut TrustedSectionSerializer),
    pub VisitRootPointers: unsafe fn(*mut TrustedSectionSerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut TrustedSectionSerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut TrustedSectionSerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut TrustedSectionSerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut TrustedSectionSerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const TrustedSectionSerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut TrustedSectionSerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut TrustedSectionSerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut TrustedSectionSerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const TrustedSectionSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut TrustedSectionSerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut TrustedSectionSerializer, u32, ExternalPointerTag) -> bool,
}

pub static TrustedSectionSerializer_VTABLE: rt::Const<(rt::VTable<TrustedSectionSerializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrustedSectionSerializer_vtable {
            destroy: TrustedSectionSerializer::dtor,
            delete: |p0| unsafe {
                TrustedSectionSerializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Serializer::VisitRootPointers(p0 as *mut Serializer, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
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
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
            SerializeDeferredObject: |p0, p1| unsafe {
                Serializer::SerializeDeferredObject(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            SerializeObjectImpl: |p0, p1, p2| unsafe {
                TrustedSectionSerializer::SerializeObjectImpl(p0, rt::same_bytes(p1), p2)
            },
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

impl TrustedSectionSerializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Serializer::OutputStatistics(this as *mut Serializer, c"TrustedSectionSerializer".as_ptr());
        SnapshotByteSink::dtor(&raw mut (*this).external_references_sink_);
        unordered_map_JSDispatchHandle_u32::__Cr_dtor_0fbf7(&raw mut (*this).dispatch_entry_indices_);
        vector_1b58::__Cr_dtor_6810b(&raw mut (*this).external_references_);
        GlobalHandleCircularQueue_HeapObject::dtor(&raw mut (*this).export_queue_);
        ObjectCacheIndexMap::dtor(&raw mut (*this).exports_);
        Serializer::dtor(this as *mut Serializer);
    }

    #[inline]
    pub unsafe fn ExternalReferencesPayload(this: *const Self) -> *const vector_JsType {
        SnapshotByteSink::data(&raw const (*this).external_references_sink_)
    }
}
