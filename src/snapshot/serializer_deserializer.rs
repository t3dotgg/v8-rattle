// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/serializer-deserializer.cc, src/snapshot/serializer-deserializer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::vector_Tagged_Object;
use crate::src::base::build_config::kPageSizeBits;
use crate::src::common::globals::{GarbageCollector, kObjectAlignmentBits};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::heap_object::{
    IsByteArray_Tagged_HeapObject, IsEmbedderDataArray, IsInternalizedString_Tagged_HeapObject,
    IsJSArrayBuffer_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsJSTypedArray_Tagged_HeapObject,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitor_vtable, VisitorSynchronization_SyncTag, root};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::snapshot::references::{SnapshotSpace, kNumberOfSnapshotSpaces};

pub unsafe fn IterateObjectCache(
    isolate: *mut Isolate,
    cache: *mut vector_Tagged_Object,
    root_id: Root,
    visitor: *mut RootVisitor,
) {
    let mut i: usize = 0;
    loop {
        // Extend the array ready to get a value when deserializing.
        if vector_Tagged_Object::size(cache) <= i {
            vector_Tagged_Object::__Cr_push_back_T_780bf(
                cache,
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            );
        }
        // During deserialization, the visitor populates the object cache and
        // eventually terminates the cache with undefined.
        ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointer)(
            visitor,
            root_id,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_TaggedImpl_1_usize_ptr(vector_Tagged_Object::__Cr_at_usize_ca7ed(
                cache, i,
            ) as *mut TaggedImpl<1, usize>)),
        );
        // We may see objects in trusted space here (outside of the main pointer
        // compression cage), so have to use SafeEquals.
        let undefined = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
        if (*vector_Tagged_Object::__Cr_at_usize_ca7ed(cache, i)).base.SafeEquals_1(undefined.base) {
            break;
        }
        i = i.wrapping_add(1);
    }
}

impl SerializerDeserializer {
    /// The startup and shared heap object caches are terminated by undefined. We
    /// visit these caches...
    ///  - during deserialization to populate it.
    ///  - during normal GC to keep its content alive.
    ///  - not during serialization. The context serializer adds to it explicitly.
    pub unsafe fn IterateStartupObjectCache(isolate: *mut Isolate, visitor: *mut RootVisitor) {
        IterateObjectCache(isolate, Isolate::startup_object_cache(isolate), root::kStartupObjectCache, visitor);
    }

    pub unsafe fn IterateSharedHeapObjectCache(isolate: *mut Isolate, visitor: *mut RootVisitor) {
        IterateObjectCache(isolate, Isolate::shared_heap_object_cache(isolate), root::kSharedHeapObjectCache, visitor);
    }

    pub unsafe fn CanBeDeferred(o: Tagged_HeapObject, slot_type: SerializerDeserializer_SlotType) -> bool {
        // HeapObjects' map slots cannot be deferred as objects are expected to have a
        // valid map immediately.
        if slot_type == serializer_deserializer_slot_type::kMapSlot {
            return false;
        }
        // * Internalized strings cannot be deferred as they might be
        //   converted to thin strings during post processing, at which point forward
        //   references to the now-thin string will already have been written.
        // * JS objects with embedder fields cannot be deferred because the
        //   serialize/deserialize callbacks need the back reference immediately to
        //   identify the object.
        // * ByteArray cannot be deferred as JSTypedArray needs the base_pointer
        //   ByteArray immediately if it's on heap.
        // * JSArrayBuffer and JSTypedArray cannot be deferred because their
        //   serializers may emit off-heap backing-store records before the object
        //   itself. Deferred objects are serialized as top-level entries, where the
        //   deserializer only expects NewObject or Synchronize bytecodes.
        // * Non-empty EmbdderDataArrays cannot be deferred because the serialize
        //   and deserialize callbacks need the back reference immediately to
        //   identify the object.
        // TODO(leszeks): Could we defer string serialization if forward references
        // were resolved after object post processing?
        !IsInternalizedString_Tagged_HeapObject(o)
            && !(IsJSObject_Tagged_HeapObject(o)
                && JSObject::GetEmbedderFieldCount(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSObject>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) > 0)
            && !IsByteArray_Tagged_HeapObject(o)
            && !IsJSArrayBuffer_Tagged_HeapObject(o)
            && !IsJSTypedArray_Tagged_HeapObject(o)
            && !(IsEmbedderDataArray(o)
                && EmbedderDataArray::length(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<EmbedderDataArray>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ) > 0)
    }
}

/// The Serializer/Deserializer class is a common superclass for Serializer and
/// Deserializer which is used to store common constants and methods used by
/// both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer {
    pub base: RootVisitor,
}
// clang-format on
// The static assert below will trigger when the number of preallocated spaces
// changed. If that happens, update the kNewObject and kBackref bytecode
// ranges in the comments below.
const _: () = assert!(4 == kNumberOfSnapshotSpaces);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer_vtable {
    pub destroy: unsafe fn(*mut SerializerDeserializer),
    pub delete: unsafe fn(*mut SerializerDeserializer),
    pub VisitRootPointers: unsafe fn(*mut SerializerDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut SerializerDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut SerializerDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut SerializerDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut SerializerDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const SerializerDeserializer) -> GarbageCollector,
}

pub static SerializerDeserializer_VTABLE: rt::Const<(rt::VTable<SerializerDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SerializerDeserializer_vtable {
            destroy: SerializerDeserializer::dtor,
            delete: |p0| unsafe {
                SerializerDeserializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| rt::pure_virtual(),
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
        },
    },));

impl SerializerDeserializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new() };
        this.base.vptr = &raw const SerializerDeserializer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }
}

pub type SerializerDeserializer_SlotType = i32;
pub mod serializer_deserializer_slot_type {
    pub const kAnySlot: i32 = 0;
    pub const kMapSlot: i32 = 1;
}

impl SerializerDeserializer {
    /// First 32 root array items.
    pub const kRootArrayConstantsCount: i32 = 0x20;

    /// 32 common raw data lengths.
    pub const kFixedRawDataCount: i32 = 0x20;

    /// 16 repeats lengths.
    pub const kFixedRepeatRootCount: i32 = 0x10;

    /// Top 128 back-referenced objects.
    pub const kFixedBackrefCount: i32 = 0x80;
}

pub type SerializerDeserializer_Bytecode = u8;
impl SerializerDeserializer {
    //
    // ---------- byte code range 0x00..0x27 ----------
    //

    /// 0x00..0x03  Allocate new object, in specified space.
    pub const kNewObject: SerializerDeserializer_Bytecode = 0;
    /// Reference to previously allocated object.
    pub const kBackref: SerializerDeserializer_Bytecode = 4;
    /// Reference to an object in the read only heap.
    pub const kReadOnlyHeapRef: SerializerDeserializer_Bytecode = 5;
    /// Object in the startup object cache.
    pub const kStartupObjectCache: SerializerDeserializer_Bytecode = 6;
    /// Root array item.
    pub const kRootArray: SerializerDeserializer_Bytecode = 7;
    /// Object provided in the attached list.
    pub const kAttachedReference: SerializerDeserializer_Bytecode = 8;
    /// Object in the shared heap object cache.
    pub const kSharedHeapObjectCache: SerializerDeserializer_Bytecode = 9;
    /// Do nothing, used for padding.
    pub const kNop: SerializerDeserializer_Bytecode = 10;
    /// A tag emitted at strategic points in the snapshot to delineate sections.
    /// If the deserializer does not find these at the expected moments then it
    /// is an indication that the snapshot and the VM do not fit together.
    /// Examine the build process for architecture, version or configuration
    /// mismatches.
    pub const kSynchronize: SerializerDeserializer_Bytecode = 11;
    /// Repeats of variable length of a root.
    pub const kVariableRepeatRoot: SerializerDeserializer_Bytecode = 12;
    /// Used for embedder-allocated backing stores for TypedArrays.
    pub const kOffHeapBackingStore: SerializerDeserializer_Bytecode = 13;
    pub const kOffHeapResizableBackingStore: SerializerDeserializer_Bytecode = 14;
    /// Used for embedder-provided serialization data for embedder fields.
    pub const kEmbedderFieldsData: SerializerDeserializer_Bytecode = 15;
    /// Used for embedder-provided serialziation data for API wrappers.
    pub const kApiWrapperFieldsData: SerializerDeserializer_Bytecode = 16;
    /// Raw data of variable length.
    pub const kVariableRawData: SerializerDeserializer_Bytecode = 17;
    /// Used to encode external references provided through the API.
    pub const kApiReference: SerializerDeserializer_Bytecode = 18;
    /// External reference referenced by id.
    pub const kExternalReference: SerializerDeserializer_Bytecode = 19;
    /// Same as three bytecodes above but for serializing sandboxed external
    /// pointer values.
    /// TODO(v8:10391): Remove them once all ExternalPointer usages are
    /// sandbox-ready.
    pub const kSandboxedApiReference: SerializerDeserializer_Bytecode = 20;
    pub const kSandboxedExternalReference: SerializerDeserializer_Bytecode = 21;
    pub const kSandboxedRawExternalReference: SerializerDeserializer_Bytecode = 22;
    /// In-place weak references.
    pub const kClearedWeakReference: SerializerDeserializer_Bytecode = 23;
    pub const kWeakPrefix: SerializerDeserializer_Bytecode = 24;
    /// Registers the current slot as a "pending" forward reference, to be later
    /// filled by a corresponding resolution bytecode.
    pub const kRegisterPendingForwardRef: SerializerDeserializer_Bytecode = 25;
    /// Resolves an existing "pending" forward reference to point to the current
    /// object.
    pub const kResolvePendingForwardRef: SerializerDeserializer_Bytecode = 26;
    /// Special construction bytecodes for the metamaps. In theory we could
    /// reuse forward-references for this, but then the forward reference would
    /// be registered during object map deserialization, before the object is
    /// allocated, so there wouldn't be a allocated object whose map field we can
    /// register as the pending field. We could either hack around this, or
    /// simply introduce this new bytecode.
    pub const kNewContextlessMetaMap: SerializerDeserializer_Bytecode = 27;
    pub const kNewContextfulMetaMap: SerializerDeserializer_Bytecode = 28;
    /// Extended maps store their actual size in bit_field_ex_, which would be
    /// written after tagged fields without special handling. As a result
    /// during deserialization of those tagged fields GC might happen and
    /// observe an extended map with not-yet initialized size.
    /// This bytecode must be serialized right after the map field.
    pub const kExtendedMapBitFieldEx: SerializerDeserializer_Bytecode = 29;
    /// When the sandbox is enabled, a prefix indicating that the following
    /// object is referenced through an indirect pointer, i.e. through an entry
    /// in a pointer table.
    pub const kTrustedPointerPrefix: SerializerDeserializer_Bytecode = 30;
    /// When the sandbox is enabled, this bytecode instructs the deserializer to
    /// initialize the "self" indirect pointer of trusted objects, which
    /// references the object's pointer table entry. As the "self" indirect
    /// pointer is always the first field after the map word, it is guaranteed
    /// that it will be deserialized before any inner objects, which may require
    /// the pointer table entry for back reference to the trusted object.
    pub const kInitializeSelfTrustedPointer: SerializerDeserializer_Bytecode = 31;
    /// This bytecode instructs the deserializer to allocate an entry in the
    /// JSDispatchTable for the host object and store the corresponding dispatch
    /// handle into the current slot.
    pub const kAllocateJSDispatchEntry: SerializerDeserializer_Bytecode = 32;
    /// A back-reference to the already allocated n-th dispatch entry.
    pub const kJSDispatchEntry: SerializerDeserializer_Bytecode = 33;
    /// A prefix indicating that the following object is referenced through a
    /// protected pointer, i.e. a pointer from one trusted object to another.
    pub const kProtectedPointerPrefix: SerializerDeserializer_Bytecode = 34;
    /// Reference to the n-th object exported by the trusted section.
    pub const kTrustedExportRef: SerializerDeserializer_Bytecode = 35;
    /// Back reference to an object in the untrusted section.
    pub const kUntrustedRef: SerializerDeserializer_Bytecode = 36;
    /// Reference to the n-th external reference in the trusted section.
    pub const kTrustedExternalRef: SerializerDeserializer_Bytecode = 37;
    /// Reference to previously allocated object, also registering it in the
    /// fixed backref table for subsequent 1-byte kFixedBackref references.
    pub const kRegisterFixedBackref: SerializerDeserializer_Bytecode = 38;
    /// The host external string's resource, as an index into the API external
    /// references. The deserializer stores a newly allocated cppgc wrapper for
    /// it. Trusted sections only; an untrusted section refers to the resource
    /// through the trusted section's table instead (kTrustedExternalRef).
    pub const kExternalStringResource: SerializerDeserializer_Bytecode = 39;
    //
    // ---------- byte code range 0x30..0x7f ----------
    //

    /// 0x30..0x3f
    pub const kFixedRepeatRoot: SerializerDeserializer_Bytecode = 0x30;
    /// 0x40..0x5f
    pub const kRootArrayConstants: SerializerDeserializer_Bytecode = 0x40;
    /// 0x60..0x7f
    pub const kFixedRawData: SerializerDeserializer_Bytecode = 0x60;
    //
    // ---------- byte code range 0x80..0xff ----------
    //

    /// 0x80..0xff
    pub const kFixedBackref: SerializerDeserializer_Bytecode = 0x80;

    /// Bytecodes that could corrupt memory outside the sandbox, which the
    /// deserializer only accepts in trusted sections. There is no default case,
    /// so that every new bytecode has to be classified here.
    #[inline]
    pub unsafe fn IsTrustedBytecode(bytecode: SerializerDeserializer_Bytecode) -> bool {
        match bytecode {
            Self::kApiReference
            | Self::kExternalReference
            | Self::kSandboxedApiReference
            | Self::kSandboxedExternalReference
            | Self::kSandboxedRawExternalReference
            | Self::kInitializeSelfTrustedPointer
            | Self::kAllocateJSDispatchEntry
            | Self::kJSDispatchEntry
            | Self::kProtectedPointerPrefix
            | Self::kExternalStringResource => return true,
            Self::kNewObject
            | Self::kBackref
            | Self::kReadOnlyHeapRef
            | Self::kStartupObjectCache
            | Self::kRootArray
            | Self::kAttachedReference
            | Self::kSharedHeapObjectCache
            | Self::kNop
            | Self::kSynchronize
            | Self::kVariableRepeatRoot
            | Self::kOffHeapBackingStore
            | Self::kOffHeapResizableBackingStore
            | Self::kEmbedderFieldsData
            | Self::kApiWrapperFieldsData
            | Self::kVariableRawData
            | Self::kClearedWeakReference
            | Self::kWeakPrefix
            | Self::kRegisterPendingForwardRef
            | Self::kResolvePendingForwardRef
            | Self::kNewContextlessMetaMap
            | Self::kNewContextfulMetaMap
            | Self::kExtendedMapBitFieldEx
            | Self::kTrustedPointerPrefix
            | Self::kTrustedExportRef
            | Self::kUntrustedRef
            | Self::kTrustedExternalRef
            | Self::kRegisterFixedBackref
            | Self::kRootArrayConstants
            | Self::kFixedRawData
            | Self::kFixedRepeatRoot
            | Self::kFixedBackref => return false,
            _ => {}
        }
        // The rest of a bytecode range, or an unused bytecode.
        false
    }
}

/// Helper class for encoding and decoding a value into and from a bytecode.
///
/// The value is encoded by allocating an entire bytecode range, and encoding
/// the value as an index in that range, starting at kMinValue; thus the range
/// of values
///   [kMinValue, kMinValue + 1, ... , kMaxValue]
/// is encoded as
///   [kBytecode, kBytecode + 1, ... , kBytecode + (N - 1)]
/// where N is the number of values, i.e. kMaxValue - kMinValue + 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer_BytecodeValueEncoder<
    const kBytecode: u8,
    const kMinValue: i32,
    const kMaxValue: i32,
    TValue = i32,
> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TValue>,
}

pub type SerializerDeserializer_BytecodeValueEncoder_128_0_127 =
    SerializerDeserializer_BytecodeValueEncoder<128, 0, 127>;

pub type SerializerDeserializer_BytecodeValueEncoder_96_1_32 = SerializerDeserializer_BytecodeValueEncoder<96, 1, 32>;

pub type SerializerDeserializer_BytecodeValueEncoder_48_2_17 = SerializerDeserializer_BytecodeValueEncoder<48, 2, 17>;

pub type SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace =
    SerializerDeserializer_BytecodeValueEncoder<0, 0, 3, SnapshotSpace>;

pub type SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex =
    SerializerDeserializer_BytecodeValueEncoder<64, 0, 31, RootIndex>;

impl SerializerDeserializer_BytecodeValueEncoder_128_0_127 {
    #[inline]
    pub unsafe fn internal_Encode_i32_132ca(value: i32) -> u8 { 128i32.wrapping_add(value) as u8 }

    #[inline]
    pub unsafe fn internal_Decode_u8_b40a9(bytecode: u8) -> i32 { (bytecode as i32).wrapping_sub(128) }
}

impl<const kBytecode: u8, const kMinValue: i32, const kMaxValue: i32>
    SerializerDeserializer_BytecodeValueEncoder<kBytecode, kMinValue, kMaxValue>
{
    #[inline]
    pub unsafe fn internal_Encode_i32_c2fe7<const N: i32>(value: i32) -> u8 {
        N.wrapping_add(value).wrapping_sub(kMinValue) as u8
    }

    #[inline]
    pub unsafe fn internal_Decode_u8_a5d49<const N: i32>(bytecode: u8) -> i32 {
        (bytecode as i32).wrapping_sub(N).wrapping_add(kMinValue)
    }
}

impl SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace {
    #[inline]
    pub unsafe fn Encode_SnapshotSpace(value: SnapshotSpace) -> u8 { value }

    #[inline]
    pub unsafe fn internal_Decode_u8_118ce(bytecode: u8) -> SnapshotSpace { bytecode }
}

impl SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex {
    #[inline]
    pub unsafe fn Encode_RootIndex(value: RootIndex) -> u8 { 64i32.wrapping_add(value as i32) as u8 }

    #[inline]
    pub unsafe fn internal_Decode_u8_38e19(bytecode: u8) -> RootIndex { (bytecode as RootIndex).wrapping_sub(64) }
}

impl SerializerDeserializer {
    /// Repeat count encoding helpers.
    pub const kFirstEncodableRepeatRootCount: i32 = 2;

    pub const kLastEncodableFixedRepeatRootCount: i32 =
        Self::kFirstEncodableRepeatRootCount + Self::kFixedRepeatRootCount - 1;

    pub const kFirstEncodableVariableRepeatRootCount: i32 = Self::kLastEncodableFixedRepeatRootCount + 1;
}

/// Encodes/decodes repeat count into a serialized variable repeat count
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer_VariableRepeatRootCount {
    pub _empty: u8,
}

impl SerializerDeserializer_VariableRepeatRootCount {
    #[inline]
    pub unsafe fn Encode(repeat_count: i32) -> i32 {
        repeat_count.wrapping_sub(SerializerDeserializer::kFirstEncodableVariableRepeatRootCount)
    }

    #[inline]
    pub unsafe fn Decode(value: i32) -> i32 {
        value.wrapping_add(SerializerDeserializer::kFirstEncodableVariableRepeatRootCount)
    }
}

impl SerializerDeserializer {
    /// This backing store reference value represents empty backing stores during
    /// serialization/deserialization.
    pub const kEmptyBackingStoreRefSentinel: u32 = 0;

    /// Number of bits used to encode the aligned chunk offset in kReadOnlyHeapRef.
    pub const kReadOnlyHeapRefOffsetBits: i32 = kPageSizeBits - kObjectAlignmentBits;
}

/// The kinds of entries in the table of external references at the start of
/// the trusted section, see kTrustedExternalRef. The kind says which pointer
/// table the deserializer adds an entry to.
pub type SerializerDeserializer_ExternalReferenceKind = u8;
pub mod serializer_deserializer_external_reference_kind {
    pub const kExternalPointer: u8 = 0;
    pub const kCppHeapPointer: u8 = 1;
    pub const kJSDispatch: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer_EncodedExternalPointer {
    pub index_bytes: [u8; 4],
    pub tag_bytes: [u8; 2],
    pub is_api_reference: bool,
}

impl SerializerDeserializer_EncodedExternalPointer {
    #[inline(always)]
    pub unsafe fn index(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn tag(&self) -> *mut ExternalPointerTag {
        (&raw const *self as *mut u8).add(4) as *mut ExternalPointerTag
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer_EncodedCppHeapPointer {
    pub index_bytes: [u8; 4],
    pub tag_bytes: [u8; 2],
    pub is_api_reference: bool,
}

impl SerializerDeserializer_EncodedCppHeapPointer {
    #[inline(always)]
    pub unsafe fn index(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn tag(&self) -> *mut CppHeapPointerTag {
        (&raw const *self as *mut u8).add(4) as *mut CppHeapPointerTag
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializer_EncodedJSDispatchEntry {
    pub builtin_bytes: [u8; 2],
    pub parameter_count_bytes: [u8; 2],
    pub padding: [u8; 3],
}

impl SerializerDeserializer_EncodedJSDispatchEntry {
    #[inline(always)]
    pub unsafe fn builtin(&self) -> *mut u16 { &raw const *self as *mut u16 }

    #[inline(always)]
    pub unsafe fn parameter_count(&self) -> *mut u16 { (&raw const *self as *mut u8).add(2) as *mut u16 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeEmbedderFieldsCallback {
    pub js_object_callback: SerializeInternalFieldsCallback,
    pub context_callback: SerializeContextDataCallback,
    pub api_wrapper_callback: SerializeAPIWrapperCallback,
}

impl SerializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn new(
        js_cb: SerializeInternalFieldsCallback,
        context_cb: SerializeContextDataCallback,
        api_wrapper_cb: SerializeAPIWrapperCallback,
    ) -> Self {
        Self { js_object_callback: js_cb, context_callback: context_cb, api_wrapper_callback: api_wrapper_cb }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeEmbedderFieldsCallback {
    pub js_object_callback: DeserializeInternalFieldsCallback,
    pub context_callback: DeserializeContextDataCallback,
    pub api_wrapper_callback: DeserializeAPIWrapperCallback,
}

impl DeserializeEmbedderFieldsCallback {
    #[inline]
    pub unsafe fn new(
        js_cb: DeserializeInternalFieldsCallback,
        context_cb: DeserializeContextDataCallback,
        api_wrapper_cb: DeserializeAPIWrapperCallback,
    ) -> Self {
        Self { js_object_callback: js_cb, context_callback: context_cb, api_wrapper_callback: api_wrapper_cb }
    }
}
