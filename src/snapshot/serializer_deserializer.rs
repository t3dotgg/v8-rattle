// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/serializer-deserializer.cc, src/snapshot/serializer-deserializer.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::common::globals::{HeapObjectReferenceType, OBJECT_ALIGNMENT_BITS};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::heap_object::{
    HeapObject, is_byte_array_heap_object, is_embedder_data_array, is_internalized_string_heap_object,
    is_js_array_buffer_heap_object, is_js_object_heap_object, is_js_typed_array_heap_object,
};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::snapshot::references::{NUMBER_OF_SNAPSHOT_SPACES, SnapshotSpace};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_map_heap_object};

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
// changed. If that happens, update the kNewObject and BACKREF bytecode
// ranges in the comments below.
const _: () = assert!(4 == NUMBER_OF_SNAPSHOT_SPACES);

impl SerializerDeserializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new() };
        this.base.vptr = rt::table!(SERIALIZER_DESERIALIZER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SerializerDeserializerSlotType {
    AnySlot,
    MapSlot,
}

pub type SerializerDeserializerBytecode = u8;
impl SerializerDeserializer {
    //
    // ---------- byte code range 0x00..0x27 ----------

    /// 0x00..0x03  Allocate new object, in specified space.
    pub const NEW_OBJECT: SerializerDeserializerBytecode = 0;
    /// Reference to previously allocated object.
    pub const BACKREF: SerializerDeserializerBytecode = 4;
    /// Reference to an object in the read only heap.
    pub const READ_ONLY_HEAP_REF: SerializerDeserializerBytecode = 5;
    /// Object in the startup object cache.
    pub const STARTUP_OBJECT_CACHE: SerializerDeserializerBytecode = 6;
    /// Root array item.
    pub const ROOT_ARRAY: SerializerDeserializerBytecode = 7;
    /// Object provided in the attached list.
    pub const ATTACHED_REFERENCE: SerializerDeserializerBytecode = 8;
    /// Object in the shared heap object cache.
    pub const SHARED_HEAP_OBJECT_CACHE: SerializerDeserializerBytecode = 9;
    /// Do nothing, used for padding.
    pub const NOP: SerializerDeserializerBytecode = 10;
    /// A tag emitted at strategic points in the snapshot to delineate sections.
    /// If the deserializer does not find these at the expected moments then it
    /// is an indication that the snapshot and the VM do not fit together.
    /// Examine the build process for architecture, version or configuration
    /// mismatches.
    pub const SYNCHRONIZE: SerializerDeserializerBytecode = 11;
    /// Repeats of variable length of a root.
    pub const VARIABLE_REPEAT_ROOT: SerializerDeserializerBytecode = 12;
    /// Used for embedder-allocated backing stores for TypedArrays.
    pub const OFF_HEAP_BACKING_STORE: SerializerDeserializerBytecode = 13;
    pub const OFF_HEAP_RESIZABLE_BACKING_STORE: SerializerDeserializerBytecode = 14;
    /// Used for embedder-provided serialization data for embedder fields.
    pub const EMBEDDER_FIELDS_DATA: SerializerDeserializerBytecode = 15;
    /// Used for embedder-provided serialziation data for API wrappers.
    pub const API_WRAPPER_FIELDS_DATA: SerializerDeserializerBytecode = 16;
    /// Raw data of variable length.
    pub const VARIABLE_RAW_DATA: SerializerDeserializerBytecode = 17;
    /// Used to encode external references provided through the API.
    pub const API_REFERENCE: SerializerDeserializerBytecode = 18;
    /// External reference referenced by id.
    pub const EXTERNAL_REFERENCE: SerializerDeserializerBytecode = 19;
    /// Same as three bytecodes above but for serializing sandboxed external
    /// pointer values.
    /// TODO(v8:10391): Remove them once all external_pointer usages are
    /// sandbox-ready.
    pub const SANDBOXED_API_REFERENCE: SerializerDeserializerBytecode = 20;
    pub const SANDBOXED_EXTERNAL_REFERENCE: SerializerDeserializerBytecode = 21;
    pub const SANDBOXED_RAW_EXTERNAL_REFERENCE: SerializerDeserializerBytecode = 22;
    /// In-place weak references.
    pub const CLEARED_WEAK_REFERENCE: SerializerDeserializerBytecode = 23;
    pub const WEAK_PREFIX: SerializerDeserializerBytecode = 24;
    /// Registers the current slot as a "pending" forward reference, to be later
    /// filled by a corresponding resolution bytecode.
    pub const REGISTER_PENDING_FORWARD_REF: SerializerDeserializerBytecode = 25;
    /// Resolves an existing "pending" forward reference to point to the current
    /// object.
    pub const RESOLVE_PENDING_FORWARD_REF: SerializerDeserializerBytecode = 26;
    /// Special construction bytecodes for the metamaps. In theory we could
    /// reuse forward-references for this, but then the forward reference would
    /// be registered during object map deserialization, before the object is
    /// allocated, so there wouldn't be a allocated object whose map field we can
    /// register as the pending field. We could either hack around this, or
    /// simply introduce this new bytecode.
    pub const NEW_CONTEXTLESS_META_MAP: SerializerDeserializerBytecode = 27;
    pub const NEW_CONTEXTFUL_META_MAP: SerializerDeserializerBytecode = 28;
    /// Extended maps store their actual size in bit_field_ex, which would be
    /// written after tagged fields without special handling. As a result
    /// during deserialization of those tagged fields GC might happen and
    /// observe an extended map with not-yet initialized size.
    /// This bytecode must be serialized right after the map field.
    pub const EXTENDED_MAP_BIT_FIELD_EX: SerializerDeserializerBytecode = 29;
    /// When the sandbox is enabled, a prefix indicating that the following
    /// object is referenced through an indirect pointer, i.e. through an entry
    /// in a pointer table.
    pub const TRUSTED_POINTER_PREFIX: SerializerDeserializerBytecode = 30;
    /// When the sandbox is enabled, this bytecode instructs the deserializer to
    /// initialize the "self" indirect pointer of trusted objects, which
    /// references the object's pointer table entry. As the "self" indirect
    /// pointer is always the first field after the map word, it is guaranteed
    /// that it will be deserialized before any inner objects, which may require
    /// the pointer table entry for back reference to the trusted object.
    pub const INITIALIZE_SELF_TRUSTED_POINTER: SerializerDeserializerBytecode = 31;
    /// This bytecode instructs the deserializer to allocate an entry in the
    /// JSDispatchTable for the host object and store the corresponding dispatch
    /// handle into the current slot.
    pub const ALLOCATE_JS_DISPATCH_ENTRY: SerializerDeserializerBytecode = 32;
    /// A back-reference to the already allocated n-th dispatch entry.
    pub const JS_DISPATCH_ENTRY: SerializerDeserializerBytecode = 33;
    /// A prefix indicating that the following object is referenced through a
    /// protected pointer, i.e. a pointer from one trusted object to another.
    pub const PROTECTED_POINTER_PREFIX: SerializerDeserializerBytecode = 34;
    /// Reference to the n-th object exported by the trusted section.
    pub const TRUSTED_EXPORT_REF: SerializerDeserializerBytecode = 35;
    /// Back reference to an object in the untrusted section.
    pub const UNTRUSTED_REF: SerializerDeserializerBytecode = 36;
    /// Reference to the n-th external reference in the trusted section.
    pub const TRUSTED_EXTERNAL_REF: SerializerDeserializerBytecode = 37;
    /// Reference to previously allocated object, also registering it in the
    /// fixed backref table for subsequent 1-byte FIXED_BACKREF references.
    pub const REGISTER_FIXED_BACKREF: SerializerDeserializerBytecode = 38;
    /// The host external string's resource, as an index into the API external
    /// references. The deserializer stores a newly allocated cppgc wrapper for
    /// it. Trusted sections only; an untrusted section refers to the resource
    /// through the trusted section's table instead (kTrustedExternalRef).
    pub const EXTERNAL_STRING_RESOURCE: SerializerDeserializerBytecode = 39;
    //
    // ---------- byte code range 0x30..0x7f ----------

    /// 0x30..0x3f
    pub const FIXED_REPEAT_ROOT: SerializerDeserializerBytecode = 0x30;
    /// 0x40..0x5f
    pub const ROOT_ARRAY_CONSTANTS: SerializerDeserializerBytecode = 0x40;
    /// 0x60..0x7f
    pub const FIXED_RAW_DATA: SerializerDeserializerBytecode = 0x60;
    //
    // ---------- byte code range 0x80..0xff ----------

    /// 0x80..0xff
    pub const FIXED_BACKREF: SerializerDeserializerBytecode = 0x80;
}

/// Helper class for encoding and decoding a value into and from a bytecode.
///
/// The value is encoded by allocating an entire bytecode range, and encoding
/// the value as an index in that range, starting at MIN_VALUE; thus the range
/// of values
///   [MIN_VALUE, MIN_VALUE + 1, ... , MAX_VALUE]
/// is encoded as
///   [Bytecode, Bytecode + 1, ... , Bytecode + (N - 1)]
/// where N is the number of values, i.e. MAX_VALUE - MIN_VALUE + 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeValueEncoder<const BYTECODE: u8, const MIN_VALUE: i32, const MAX_VALUE: i32, TValue = i32> {
    pub _empty: u8,
    pub _of: PhantomData<TValue>,
}

impl BytecodeValueEncoder<{ SerializerDeserializer::FIXED_BACKREF }, 0, 127> {
    #[inline]
    // DCHECK(IsEncodable(value));
    pub unsafe fn encode_fixed_backref(value: i32) -> u8 {
        SerializerDeserializer::FIXED_BACKREF.wrapping_add(value as u8)
    }

    #[inline]
    // DCHECK(base::IsInRange(bytecode, Encode(static_cast<TValue>(MIN_VALUE)),
    //     Encode(static_cast<TValue>(MAX_VALUE))));
    pub unsafe fn decode_fixed_backref(bytecode: u8) -> i32 {
        bytecode as i32 - SerializerDeserializer::FIXED_BACKREF as i32
    }
}

impl<const BYTECODE: u8, const MIN_VALUE: i32, const MAX_VALUE: i32>
    BytecodeValueEncoder<BYTECODE, MIN_VALUE, MAX_VALUE>
{
    #[inline]
    // DCHECK(IsEncodable(value));
    pub unsafe fn encode<const N: u8>(value: i32) -> u8 { BYTECODE.wrapping_add(value as u8).wrapping_sub(N) }

    #[inline]
    // DCHECK(base::IsInRange(bytecode, Encode(static_cast<TValue>(MIN_VALUE)),
    //     Encode(static_cast<TValue>(MAX_VALUE))));
    pub unsafe fn decode(bytecode: u8) -> i32 { (bytecode as i32 - BYTECODE as i32).wrapping_add(MIN_VALUE) }
}

impl BytecodeValueEncoder<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace> {
    #[inline]
    // DCHECK(IsEncodable(value));
    pub unsafe fn encode(value: SnapshotSpace) -> u8 { SerializerDeserializer::NEW_OBJECT.wrapping_add(value as u8) }

    #[inline]
    // DCHECK(base::IsInRange(bytecode, Encode(static_cast<TValue>(MIN_VALUE)),
    //     Encode(static_cast<TValue>(MAX_VALUE))));
    pub unsafe fn decode(bytecode: u8) -> SnapshotSpace {
        SnapshotSpace::from_raw((bytecode as i32 - SerializerDeserializer::NEW_OBJECT as i32) as u8)
    }
}

impl BytecodeValueEncoder<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex> {
    #[inline]
    // DCHECK(IsEncodable(value));
    pub unsafe fn encode(value: RootIndex) -> u8 {
        SerializerDeserializer::ROOT_ARRAY_CONSTANTS.wrapping_add(value as u8)
    }

    #[inline]
    // DCHECK(base::IsInRange(bytecode, Encode(static_cast<TValue>(MIN_VALUE)),
    //     Encode(static_cast<TValue>(MAX_VALUE))));
    pub unsafe fn decode(bytecode: u8) -> RootIndex {
        RootIndex::from_raw((bytecode as i32 - SerializerDeserializer::ROOT_ARRAY_CONSTANTS as i32) as u16)
    }
}

/// Encodes/decodes repeat count into a serialized variable repeat count
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableRepeatRootCount {
    pub _empty: u8,
}

impl VariableRepeatRootCount {
    #[inline]
    // DCHECK(IsEncodable(repeat_count));
    pub unsafe fn encode(repeat_count: i32) -> i32 {
        repeat_count.wrapping_sub(SerializerDeserializer::FIRST_ENCODABLE_VARIABLE_REPEAT_ROOT_COUNT)
    }

    #[inline]
    pub unsafe fn decode(value: i32) -> i32 {
        value.wrapping_add(SerializerDeserializer::FIRST_ENCODABLE_VARIABLE_REPEAT_ROOT_COUNT)
    }
}

/// The kinds of entries in the table of external references at the start of
/// the trusted section, see kTrustedExternalRef. The kind says which pointer
/// table the deserializer adds an entry to.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExternalReferenceKind {
    ExternalPointer,
    CppHeapPointer,
    JSDispatch,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedExternalPointer {
    pub index_bytes: [u8; 4],
    pub tag_bytes: [u8; 2],
    pub is_api_reference: bool,
}

impl EncodedExternalPointer {
    #[inline(always)]
    pub unsafe fn index(&self) -> *mut u32 { &raw const self.index_bytes as *mut u32 }

    #[inline(always)]
    pub unsafe fn tag(&self) -> *mut ExternalPointerTag { &raw const self.tag_bytes as *mut ExternalPointerTag }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedCppHeapPointer {
    pub index_bytes: [u8; 4],
    pub tag_bytes: [u8; 2],
    pub is_api_reference: bool,
}

impl EncodedCppHeapPointer {
    #[inline(always)]
    pub unsafe fn index(&self) -> *mut u32 { &raw const self.index_bytes as *mut u32 }

    #[inline(always)]
    pub unsafe fn tag(&self) -> *mut CppHeapPointerTag { &raw const self.tag_bytes as *mut CppHeapPointerTag }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodedJSDispatchEntry {
    pub builtin_bytes: [u8; 2],
    pub parameter_count_bytes: [u8; 2],
    pub padding: [u8; 3],
}

impl EncodedJSDispatchEntry {
    #[inline(always)]
    pub unsafe fn builtin(&self) -> *mut u16 { &raw const self.builtin_bytes as *mut u16 }

    #[inline(always)]
    pub unsafe fn parameter_count(&self) -> *mut u16 { &raw const self.parameter_count_bytes as *mut u16 }
}

impl SerializerDeserializerSlotType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::AnySlot as i32 || number > Self::MapSlot as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl SerializerDeserializer {
    /// First 32 root array items.
    pub const ROOT_ARRAY_CONSTANTS_COUNT: i32 = 0x20;

    /// 32 common raw data lengths.
    pub const FIXED_RAW_DATA_COUNT: i32 = 0x20;

    /// 16 repeats lengths.
    pub const FIXED_REPEAT_ROOT_COUNT: i32 = 0x10;

    /// Top 128 back-referenced objects.
    pub const FIXED_BACKREF_COUNT: i32 = 0x80;

    /// Bytecodes that could corrupt memory outside the sandbox, which the
    /// deserializer only accepts in trusted sections. There is no default case,
    /// so that every new bytecode has to be classified here.
    #[inline]
    pub unsafe fn is_trusted_bytecode(bytecode: SerializerDeserializerBytecode) -> bool {
        match bytecode {
            Self::API_REFERENCE
            | Self::EXTERNAL_REFERENCE
            | Self::SANDBOXED_API_REFERENCE
            | Self::SANDBOXED_EXTERNAL_REFERENCE
            | Self::SANDBOXED_RAW_EXTERNAL_REFERENCE
            | Self::INITIALIZE_SELF_TRUSTED_POINTER
            | Self::ALLOCATE_JS_DISPATCH_ENTRY
            | Self::JS_DISPATCH_ENTRY
            | Self::PROTECTED_POINTER_PREFIX
            | Self::EXTERNAL_STRING_RESOURCE => return true,
            Self::NEW_OBJECT
            | Self::BACKREF
            | Self::READ_ONLY_HEAP_REF
            | Self::STARTUP_OBJECT_CACHE
            | Self::ROOT_ARRAY
            | Self::ATTACHED_REFERENCE
            | Self::SHARED_HEAP_OBJECT_CACHE
            | Self::NOP
            | Self::SYNCHRONIZE
            | Self::VARIABLE_REPEAT_ROOT
            | Self::OFF_HEAP_BACKING_STORE
            | Self::OFF_HEAP_RESIZABLE_BACKING_STORE
            | Self::EMBEDDER_FIELDS_DATA
            | Self::API_WRAPPER_FIELDS_DATA
            | Self::VARIABLE_RAW_DATA
            | Self::CLEARED_WEAK_REFERENCE
            | Self::WEAK_PREFIX
            | Self::REGISTER_PENDING_FORWARD_REF
            | Self::RESOLVE_PENDING_FORWARD_REF
            | Self::NEW_CONTEXTLESS_META_MAP
            | Self::NEW_CONTEXTFUL_META_MAP
            | Self::EXTENDED_MAP_BIT_FIELD_EX
            | Self::TRUSTED_POINTER_PREFIX
            | Self::TRUSTED_EXPORT_REF
            | Self::UNTRUSTED_REF
            | Self::TRUSTED_EXTERNAL_REF
            | Self::REGISTER_FIXED_BACKREF
            | Self::ROOT_ARRAY_CONSTANTS
            | Self::FIXED_RAW_DATA
            | Self::FIXED_REPEAT_ROOT
            | Self::FIXED_BACKREF => return false,
            _ => {}
        }
        // The rest of a bytecode range, or an unused bytecode.
        false
    }

    /// Repeat count encoding helpers.
    pub const FIRST_ENCODABLE_REPEAT_ROOT_COUNT: i32 = 2;

    pub const LAST_ENCODABLE_FIXED_REPEAT_ROOT_COUNT: i32 =
        Self::FIRST_ENCODABLE_REPEAT_ROOT_COUNT + Self::FIXED_REPEAT_ROOT_COUNT - 1;

    pub const FIRST_ENCODABLE_VARIABLE_REPEAT_ROOT_COUNT: i32 = Self::LAST_ENCODABLE_FIXED_REPEAT_ROOT_COUNT + 1;

    /// This backing store reference value represents empty backing stores during
    /// serialization/deserialization.
    pub const EMPTY_BACKING_STORE_REF_SENTINEL: u32 = 0;

    /// Number of bits used to encode the aligned chunk offset in READ_ONLY_HEAP_REF.
    pub const READ_ONLY_HEAP_REF_OFFSET_BITS: i32 = PAGE_SIZE_BITS - OBJECT_ALIGNMENT_BITS;
}

impl ExternalReferenceKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::JSDispatch as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerDeserializerVtable {
    pub destroy: unsafe fn(*mut SerializerDeserializer),
    pub delete: unsafe fn(*mut SerializerDeserializer),
    pub visit_root_pointers: unsafe fn(*mut SerializerDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut SerializerDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut SerializerDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut SerializerDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut SerializerDeserializer, u32),
    pub collector: unsafe fn(*const SerializerDeserializer) -> i32,
}

pub static SERIALIZER_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SerializerDeserializerVtable {
            destroy: SerializerDeserializer::destroy,
            delete: |p0| unsafe {
                SerializerDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| rt::pure_virtual(),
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
        },
    },));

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

pub unsafe fn iterate_object_cache(
    isolate: *mut Isolate,
    cache: *mut vector<TaggedObject, allocator<TaggedObject>>,
    root_id: Root,
    visitor: *mut RootVisitor,
) {
    let mut i: usize = 0;
    loop {
        // Extend the array ready to get a value when deserializing.
        if vector::size(cache) <= i {
            vector::push_back(cache, TaggedObject::from_tagged_impl(Smi::zero().base));
        }
        // During deserialization, the visitor populates the object cache and
        // eventually terminates the cache with undefined.
        RootVisitor::dyn_visit_root_pointer(
            visitor,
            root_id,
            ptr::null(),
            FullObjectSlot::with_object(
                vector::at_mut(cache, i) as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>
            ),
        );
        // We may see objects in trusted space here (outside of the main pointer
        // compression cage), so have to use safe_equals.
        let undefined =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
        if (*vector::at_mut(cache, i)).base.safe_equals(undefined.base) {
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
    pub unsafe fn iterate_startup_object_cache(isolate: *mut Isolate, visitor: *mut RootVisitor) {
        iterate_object_cache(isolate, Isolate::startup_object_cache(isolate), Root::StartupObjectCache, visitor);
    }

    pub unsafe fn iterate_shared_heap_object_cache(isolate: *mut Isolate, visitor: *mut RootVisitor) {
        iterate_object_cache(isolate, Isolate::shared_heap_object_cache(isolate), Root::SharedHeapObjectCache, visitor);
    }

    pub unsafe fn can_be_deferred(o: TaggedHeapObject, slot_type: SerializerDeserializerSlotType) -> bool {
        // HeapObjects' map slots cannot be deferred as objects are expected to have a
        // valid map immediately.
        if matches!(slot_type, SerializerDeserializerSlotType::MapSlot) {
            rt::dcheck!(is_map_heap_object(o));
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
        //   deserializer only expects new_object or Synchronize bytecodes.
        // * Non-empty EmbdderDataArrays cannot be deferred because the serialize
        //   and deserialize callbacks need the back reference immediately to
        //   identify the object.
        // TODO(leszeks): Could we defer string serialization if forward references
        // were resolved after object post processing?
        !is_internalized_string_heap_object(o)
            && !(is_js_object_heap_object(o)
                && JSObject::get_embedder_field_count(cast::<JSObject, HeapObject, _, Tagged<JSObject>>(o).arrow()) > 0)
            && !is_byte_array_heap_object(o)
            && !is_js_array_buffer_heap_object(o)
            && !is_js_typed_array_heap_object(o)
            && !(is_embedder_data_array(o)
                && EmbedderDataArray::length(
                    cast::<EmbedderDataArray, HeapObject, _, Tagged<EmbedderDataArray>>(o).arrow(),
                ) > 0)
    }
}
