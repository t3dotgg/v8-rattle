// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/value-serializer.cc, src/objects/value-serializer.h

use crate::instance_types;
use crate::include::{v8_isolate, v8_object};
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_internal::SMI_VALUE_SIZE;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_copy, nothing};
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::{
    SharedImmutableArrayBufferMode, SharedValueConveyor, ValueDeserializerDelegate, ValueSerializerDelegate,
};
use crate::lib::algorithm::find_ptr_wrap_iter_3;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{eq_wrap_iter, sub_wrap_iter};
use crate::lib::math::isnan_f64;
use crate::lib::memory::shared_ptr;
use crate::lib::string_view::string_view;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::VectorBackingStore_2;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::platform::memory::{free, realloc};
use crate::src::base::strong_alias::{InitializedFlag, ResizableFlag, SharedFlag};
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list};
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    AllocationHint, AllocationType, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, MinimumCapacity,
    NewJSObjectType, ShouldThrow, StoreOrigin,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::execution::isolate::{Isolate, maybe_return, maybe_return_null, stack_check};
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, MessageFormatter, StackTraceCollection};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleUndefinedUnionString, DirectHandleVector, Handle, HandleScope, Handle_2,
    direct_handle_tagged,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use crate::src::heap::factory::ArrayStorageAllocationMode;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::{heap_object, instance_type};
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::dictionary::{NumberDictionaryBaseShape, SimpleNumberDictionary, SimpleNumberDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_bigint, is_heap_number, is_js_array_buffer, is_js_rab_gsab_data_view_heap_object,
    is_js_typed_array_heap_object, is_string_heap_object, is_wasm_memory_object,
};
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{is_js_receiver, is_js_typed_array, is_name, is_string};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_collection::{JSMap, JSSet};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSDate, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::managed::TypeIdForManaged;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{
    EnforceDefineSemantics, Object, WriteBarrierMode, is_callable_heap_object, is_special_receiver_instance_type,
};
use crate::src::objects::oddball::{False, Null, Oddball, True, Undefined};
use crate::src::objects::oddball_predicates::{is_false_object, is_the_hole_object, is_true_object, is_undefined_object};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{DONT_ENUM, ENUMERABLE_STRINGS, FROZEN, NONE, PropertyLocation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, InternalizedString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{JSAny, Number};
use crate::src::regexp::regexp::RegExp;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::utils::identity_map::IdentityMapZoneAllocationPolicy;
use crate::src::wasm::wasm_limits::{SPEC_MAX_MEMORY32_PAGES, SPEC_MAX_MEMORY64_PAGES};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmModuleObject};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_symbol, src::objects::object_predicates::is_heap_object,
    src::objects::object_predicates::is_shared, src::objects::objects::is_custom_elements_receiver_map,
    src::objects::property_details::PropertyKind,
};

/// Writes V8 objects in a binary format that allows the objects to be cloned
/// according to the HTML structured clone algorithm.
///
/// Format is based on Blink's previous serialization logic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer {
    pub isolate: Ptr<Isolate>,
    pub delegate: Ptr<ValueSerializerDelegate>,
    pub buffer: Ptr<u8>,
    pub buffer_size: usize,
    pub buffer_capacity: usize,
    pub has_custom_host_objects: bool,
    pub treat_array_buffer_views_as_host_objects: bool,
    pub out_of_memory: bool,
    pub zone: Zone,
    /// To avoid extra lookups in the identity map, ID+1 is actually stored in the
    /// map (checking if the used identity is zero is the fast way of checking if
    /// the entry is new).
    pub id_map: IdentityMapZoneAllocationPolicy<u32>,
    pub next_id: u32,
    /// A similar map, for transferred array buffers.
    pub array_buffer_transfer_map: IdentityMapZoneAllocationPolicy<u32>,
    /// The conveyor used to keep shared objects alive.
    pub shared_object_conveyor: Ptr<SharedObjectConveyorHandles>,
    pub share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    pub shared_immutable_backing_stores: VectorBackingStore_2,
}

impl ValueSerializer {
    #[inline]
    pub unsafe fn release_shared_immutable_backing_stores(&self, ret: Ptr<VectorBackingStore_2>) {
        *ret.m() = VectorBackingStore_2::new_move(self.shared_immutable_backing_stores.p());
    }
}

/// Deserializes values from data written with ValueSerializer, or a compatible
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer {
    pub isolate: Ptr<Isolate>,
    pub delegate: Ptr<ValueDeserializerDelegate>,
    pub position: Ptr<u8>,
    pub end: Ptr<u8>,
    pub version: u32,
    pub next_id: u32,
    pub version_13_broken_data_mode: bool,
    pub suppress_deserialization_errors: bool,
    /// Always global handles.
    pub id_map: Handle_2<FixedArray>,
    pub array_buffer_transfer_map: MaybeHandle<SimpleNumberDictionary>,
    /// The conveyor used to keep shared objects alive.
    pub shared_object_conveyor: Ptr<SharedObjectConveyorHandles>,
    pub shared_immutable_backing_stores: VectorBackingStore_2,
}

impl ValueDeserializer {
    /// Reads the underlying wire format version. Likely mostly to be useful to
    /// legacy code reading old wire format versions. Must be called after
    /// read_header.
    #[inline]
    pub unsafe fn get_wire_format_version(&self) -> u32 { self.version }

    #[inline]
    pub unsafe fn set_shared_immutable_backing_stores(&self, stores: Ptr<VectorBackingStore_2>) {
        self.shared_immutable_backing_stores.assign_move_move(stores);
    }
}

// WARNING: This serialization format MUST remain backward compatible!
//
// This format is used by APIs to persist values to disk, e.g. IndexedDB.
//
// Backward compatibility means that when the format changes, deserializing
// valid values in the older format must behave identically as before the
// change. To maintain compatibility, either a format change does not affect the
// deserializing behavior of valid values in the older format, or the
// LATEST_VERSION constant is bumped.
//
// Adding a new tag is backwards compatible because no valid serialized value in
// older formats would contain the new object tag.
//
// On the other hand, changing the format of a particular tag is backwards
// incompatible and the version must be bumped. For example, a JSArrayBufferView
// tag prior to version 14 was followed by the sub-tag, the byte offset, and the
// byte length. Starting with version 14, a JSArrayBufferView tag is followed by
// the sub-tag, the byte offset, the byte length, and flags. Due the addition of
// flags, older valid serialized values for JSArrayBufferViews would be
// misinterpreted by newer deserializers. This requires the version to be bumped
// and the deserializer to handle both the old and new formats depending on the
// version.

/// Version 9: (imported from Blink)
/// Version 10: one-byte (Latin-1) strings
/// Version 11: properly separate undefined from the hole in arrays
/// Version 12: regexp and string objects share normal string encoding
/// Version 13: host objects have an explicit tag (rather than handling all
///             unknown tags)
/// Version 14: flags for JSArrayBufferViews
/// Version 15: support for shared objects with an explicit tag
/// Version 16: don't truncate JSArrayBuffer's and JSArrayBufferView's lengths
///             and offsets to 32-bit values and write full size_t's instead,
///             make sure deserializer is ready to handle 64-bit values even on
///             32-bit architectures. Allow serialization of resizable
///             ArrayBuffers with maxByteLength larger than 4GB.
///
/// WARNING: Increasing this value is a change which cannot safely be rolled
/// back without breaking compatibility with data stored on disk. It is
/// strongly recommended that you do not make such changes near a release
/// milestone branch point.
///
/// Recent changes are routinely reverted in preparation for branch, and this
/// has been the cause of at least one bug in the past.
pub const LATEST_VERSION: u32 = 16;

pub unsafe fn bytes_needed_for_varint(mut value: u32) -> usize {
    let mut result: usize = 0;
    loop {
        result = result.wrapping_add(1);
        value >>= 7;
        if value == 0 {
            break;
        }
    }
    result
}

pub type SerializationTag = u8;
pub mod serialization_tag {
    /// version:uint32_t (if at beginning of data, sets version > 0)
    pub const VERSION: u8 = 0xFF;
    /// ignore
    pub const PADDING: u8 = 0;
    /// refTableSize:uint32_t (previously used for sanity checks; safe to ignore)
    pub const VERIFY_OBJECT_COUNT: u8 = b'?';
    /// Oddballs (no data).
    pub const THE_HOLE: u8 = b'-';
    pub const UNDEFINED: u8 = b'_';
    pub const NULL: u8 = b'0';
    pub const TRUE: u8 = b'T';
    pub const FALSE: u8 = b'F';
    /// Number represented as 32-bit integer, ZigZag-encoded
    /// (like sint32 in protobuf)
    pub const INT32: u8 = b'I';
    /// Number represented as 32-bit unsigned integer, varint-encoded
    /// (like uint32 in protobuf)
    pub const UINT32: u8 = b'U';
    /// Number represented as a 64-bit double.
    /// Host byte order is used (N.B. this makes the format non-portable).
    pub const DOUBLE: u8 = b'N';
    /// BigInt. Bitfield:uint32_t, then raw digits storage.
    pub const BIGINT: u8 = b'Z';
    /// byteLength:uint32_t, then raw data
    pub const UTF8_STRING: u8 = b'S';
    pub const ONE_BYTE_STRING: u8 = b'"';
    pub const TWO_BYTE_STRING: u8 = b'c';
    /// Reference to a serialized object. objectID:uint32_t
    pub const OBJECT_REFERENCE: u8 = b'^';
    /// Beginning of a JS object.
    pub const BEGIN_JS_OBJECT: u8 = b'o';
    /// End of a JS object. numProperties:uint32_t
    pub const END_JS_OBJECT: u8 = b'{';
    /// Beginning of a sparse JS array. length:uint32_t
    /// Elements and properties are written as key/value pairs, like objects.
    pub const BEGIN_SPARSE_JS_ARRAY: u8 = b'a';
    /// End of a sparse JS array. numProperties:uint32_t length:uint32_t
    pub const END_SPARSE_JS_ARRAY: u8 = b'@';
    /// Beginning of a dense JS array. length:uint32_t
    /// |length| elements, followed by properties as key/value pairs
    pub const BEGIN_DENSE_JS_ARRAY: u8 = b'A';
    /// End of a dense JS array. numProperties:uint32_t length:uint32_t
    pub const END_DENSE_JS_ARRAY: u8 = b'$';
    /// Date. millisSinceEpoch:double
    pub const DATE: u8 = b'D';
    /// Boolean object. No data.
    pub const TRUE_OBJECT: u8 = b'y';
    pub const FALSE_OBJECT: u8 = b'x';
    /// Number object. value:double
    pub const NUMBER_OBJECT: u8 = b'n';
    /// BigInt object. Bitfield:uint32_t, then raw digits storage.
    pub const BIGINT_OBJECT: u8 = b'z';
    /// String object, UTF-8 encoding. byteLength:uint32_t, then raw data.
    pub const STRING_OBJECT: u8 = b's';
    /// Regular expression, UTF-8 encoding. byteLength:uint32_t, raw data,
    /// flags:uint32_t.
    pub const REGEXP: u8 = b'R';
    /// Beginning of a JS map.
    pub const BEGIN_JS_MAP: u8 = b';';
    /// End of a JS map. length:uint32_t.
    pub const END_JS_MAP: u8 = b':';
    /// Beginning of a JS set.
    pub const BEGIN_JS_SET: u8 = 39;
    /// End of a JS set. length:uint32_t.
    pub const END_JS_SET: u8 = b',';
    /// Array buffer. byteLength:uint32_t, then raw data.
    pub const ARRAY_BUFFER: u8 = b'B';
    /// Immutable array buffer. byteLength:uint32_t, then raw data.
    pub const IMMUTABLE_ARRAY_BUFFER: u8 = b'C';
    /// Shared immutable array buffer (zero-copy for postMessage).
    /// backingStoreID:uint32_t
    pub const SHARED_IMMUTABLE_ARRAY_BUFFER: u8 = b'E';
    /// Resizable array buffer. byteLength:uint32_t, maxLength:uint32_t, raw data.
    pub const RESIZABLE_ARRAY_BUFFER: u8 = b'~';
    /// Array buffer (transferred). transferID:uint32_t
    pub const ARRAY_BUFFER_TRANSFER: u8 = b't';
    /// View into an array buffer.
    /// subtag:ArrayBufferViewTag, byteOffset:uint32_t, byteLength:uint32_t
    /// For typed arrays, byteOffset and byteLength must be divisible by the size
    /// of the element.
    /// Note: kArrayBufferView is special, and should have an ArrayBuffer (or an
    /// ObjectReference to one) serialized just before it. This is a quirk arising
    /// from the previous stack-based implementation.
    pub const ARRAY_BUFFER_VIEW: u8 = b'V';
    /// Shared array buffer. transferID:uint32_t
    pub const SHARED_ARRAY_BUFFER: u8 = b'u';
    /// A HeapObject shared across Isolates. sharedValueID:uint32_t
    pub const SHARED_OBJECT: u8 = b'p';
    /// A wasm module object transfer. next value is its index.
    pub const WASM_MODULE_TRANSFER: u8 = b'w';
    /// The delegate is responsible for processing all following data.
    /// This "escapes" to whatever wire format the delegate chooses.
    pub const HOST_OBJECT: u8 = 92;
    /// A transferred WebAssembly.Memory object. maximumPages:int32_t, then by
    /// SharedArrayBuffer tag and its data.
    pub const WASM_MEMORY_TRANSFER: u8 = b'm';
    /// A list of (subtag: ErrorTag, [subtag dependent data]). See ErrorTag for
    /// details.
    pub const ERROR: u8 = b'r';
    /// The following tags are reserved because they were in use in Chromium before
    /// the HOST_OBJECT tag was introduced in format version 13, at
    ///   v8           refs/heads/master@{#43466}
    ///   chromium/src refs/heads/master@{#453568}
    ///
    /// They must not be reused without a version check to prevent old values from
    /// starting to deserialize incorrectly. For simplicity, it's recommended to
    /// avoid them altogether.
    ///
    /// This is the set of tags that existed in SerializationTag.h at that time and
    /// still exist at the time of this writing (i.e., excluding those that were
    /// removed on the Chromium side because there should be no real user data
    /// containing them).
    ///
    /// It might be possible to also free up other tags which were never persisted
    /// (e.g. because they were used only for transfer) in the future.
    pub const LEGACY_RESERVED_MESSAGE_PORT: u8 = b'M';
    pub const LEGACY_RESERVED_BLOB: u8 = b'b';
    pub const LEGACY_RESERVED_BLOB_INDEX: u8 = b'i';
    pub const LEGACY_RESERVED_FILE: u8 = b'f';
    pub const LEGACY_RESERVED_FILE_INDEX: u8 = b'e';
    pub const LEGACY_RESERVED_DOM_FILE_SYSTEM: u8 = b'd';
    pub const LEGACY_RESERVED_FILE_LIST: u8 = b'l';
    pub const LEGACY_RESERVED_FILE_LIST_INDEX: u8 = b'L';
    pub const LEGACY_RESERVED_IMAGE_DATA: u8 = b'#';
    pub const LEGACY_RESERVED_IMAGE_BITMAP: u8 = b'g';
    pub const LEGACY_RESERVED_IMAGE_BITMAP_TRANSFER: u8 = b'G';
    pub const LEGACY_RESERVED_OFFSCREEN_CANVAS: u8 = b'H';
    pub const LEGACY_RESERVED_CRYPTO_KEY: u8 = b'K';
    pub const LEGACY_RESERVED_RTC_CERTIFICATE: u8 = b'k';
}

pub type ArrayBufferViewTag = u8;
pub mod array_buffer_view_tag {
    pub const INT8_ARRAY: u8 = b'b';
    pub const UINT8_ARRAY: u8 = b'B';
    pub const UINT8_CLAMPED_ARRAY: u8 = b'C';
    pub const INT16_ARRAY: u8 = b'w';
    pub const UINT16_ARRAY: u8 = b'W';
    pub const INT32_ARRAY: u8 = b'd';
    pub const UINT32_ARRAY: u8 = b'D';
    pub const FLOAT16_ARRAY: u8 = b'h';
    pub const FLOAT32_ARRAY: u8 = b'f';
    pub const FLOAT64_ARRAY: u8 = b'F';
    pub const BIGINT64_ARRAY: u8 = b'q';
    pub const BIG_UINT64_ARRAY: u8 = b'Q';
    pub const DATA_VIEW: u8 = b'?';
}

/// Sub-tags only meaningful for error serialization.
pub type ErrorTag = u8;
pub mod error_tag {
    /// The error is an EvalError. No accompanying data.
    pub const EVAL_ERROR_PROTOTYPE: u8 = b'E';
    /// The error is a range_error. No accompanying data.
    pub const RANGE_ERROR_PROTOTYPE: u8 = b'R';
    /// The error is a reference_error. No accompanying data.
    pub const REFERENCE_ERROR_PROTOTYPE: u8 = b'F';
    /// The error is a syntax_error. No accompanying data.
    pub const SYNTAX_ERROR_PROTOTYPE: u8 = b'S';
    /// The error is a type_error. No accompanying data.
    pub const TYPE_ERROR_PROTOTYPE: u8 = b'T';
    /// The error is a URIError. No accompanying data.
    pub const URI_ERROR_PROTOTYPE: u8 = b'U';
    /// Followed by message: string.
    pub const MESSAGE: u8 = b'm';
    /// Followed by a JS object: cause.
    pub const CAUSE: u8 = b'c';
    /// Followed by stack: string.
    pub const STACK: u8 = b's';
    /// The end of this error information.
    pub const END: u8 = b'.';
}

pub type WasmMemoryArrayBufferTag = u8;
pub mod wasm_memory_array_buffer_tag {
    pub const FIXED_LENGTH: u8 = b'f';
    pub const RESIZABLE: u8 = b'r';
}

impl ValueSerializer {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        self.construct_with_delegate(isolate, Ptr::null(), share_immutable_array_buffer);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_with_delegate(
        &self,
        isolate: Ptr<Isolate>,
        delegate: Ptr<ValueSerializerDelegate>,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        self.m().isolate = isolate;
        self.m().delegate = delegate;
        self.m().buffer = Ptr::null();
        self.m().buffer_size = 0;
        self.m().buffer_capacity = 0;
        self.m().has_custom_host_objects = false;
        self.m().treat_array_buffer_views_as_host_objects = false;
        self.m().out_of_memory = false;
        self.zone.construct(isolate.allocator(), c"ValueSerializer".p());
        self.m().id_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            isolate.heap_mut(),
            ZoneAllocationPolicy::with_zone(self.zone.p()),
        );
        self.m().next_id = 0;
        self.m().array_buffer_transfer_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            isolate.heap_mut(),
            ZoneAllocationPolicy::with_zone(self.zone.p()),
        );
        self.m().shared_object_conveyor = Ptr::null();
        self.m().share_immutable_array_buffer = share_immutable_array_buffer;
        self.m().shared_immutable_backing_stores = VectorBackingStore_2::new();
        if !self.delegate.is_null() {
            let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
            self.m().has_custom_host_objects = self.delegate.dyn_has_custom_host_object(v8_isolate);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        // DCHECK_IMPLIES(!buffer && !out_of_memory && share_immutable_array_buffer ==
        //     v8::ValueSerializer::SharedImmutableArrayBufferMode::kEnabled &&
        //     v8_flags.js_postmessage_share_immutable_arraybuffer, shared_immutable_backing_stores.empty());
        if !self.buffer.is_null() {
            if !self.delegate.is_null() {
                self.delegate.dyn_free_buffer_memory(self.buffer.cast());
            } else {
                free(self.buffer.cast());
            }
        }
        self.shared_immutable_backing_stores.destroy_2();
        self.array_buffer_transfer_map.destroy();
        self.id_map.destroy();
        self.zone.destroy();
    }

    /// Writes out a header, which includes the format version.
    pub unsafe fn write_header(&self) {
        self.write_tag(serialization_tag::VERSION);
        self.write_varint_u32(LATEST_VERSION);
    }

    /// Indicate whether to treat ArrayBufferView objects as host objects,
    /// i.e. pass them to Delegate::write_host_object. This should not be
    /// called when no Delegate was passed.
    ///
    /// The default is not to treat ArrayBufferViews as host objects.
    pub unsafe fn set_treat_array_buffer_views_as_host_objects(&self, mode: bool) {
        self.m().treat_array_buffer_views_as_host_objects = mode;
    }

    /// Writing the wire format.
    pub unsafe fn write_tag(&self, tag: SerializationTag) {
        let mut raw_tag = tag;
        self.write_raw_bytes(raw_tag.p().cast(), size_of::<u8>());
    }

    pub unsafe fn write_varint_u8(&self, mut value: u8) {
        // Writes an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        let mut stack_buffer = rt::room!([u8; 2]);
        let mut next_byte = stack_buffer[0].p();
        loop {
            *next_byte.m() = (value & 0x7F) | 0x80;
            next_byte = next_byte.add(1);
            value >>= 7;
            if value == 0 {
                break;
            }
        }
        *next_byte.sub(1).m() &= 0x7F;
        self.write_raw_bytes(stack_buffer.p().cast(), rt::ptr_diff(next_byte, stack_buffer.p().cast::<u8>()) as usize);
    }

    pub unsafe fn write_varint_u32(&self, mut value: u32) {
        // Writes an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        rt::local!(stack_buffer, [u8; 5]);
        let mut next_byte = stack_buffer[0].p();
        loop {
            *next_byte.m() = ((value & 0x7F) | 0x80) as u8;
            next_byte = next_byte.add(1);
            value >>= 7;
            if value == 0 {
                break;
            }
        }
        *next_byte.sub(1).m() &= 0x7F;
        self.write_raw_bytes(stack_buffer.cast(), rt::ptr_diff(next_byte, stack_buffer.cast::<u8>()) as usize);
    }

    pub unsafe fn write_varint_usize(&self, mut value: usize) {
        // Writes an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        rt::local!(stack_buffer, [u8; 10]);
        let mut next_byte = stack_buffer[0].p();
        loop {
            *next_byte.m() = ((value & 0x7F) | 0x80) as u8;
            next_byte = next_byte.add(1);
            value >>= 7;
            if value == 0 {
                break;
            }
        }
        *next_byte.sub(1).m() &= 0x7F;
        self.write_raw_bytes(stack_buffer.cast(), rt::ptr_diff(next_byte, stack_buffer.cast::<u8>()) as usize);
    }

    pub unsafe fn write_zig_zag(&self, value: i32) {
        // Writes a signed integer as a varint using ZigZag encoding (i.e. 0 is
        // encoded as 0, -1 as 1, 1 as 2, -2 as 3, and so on).
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        // Note that this implementation relies on the right shift being arithmetic.
        self.write_varint_u32(((value << 1) ^ value.wrapping_shr((8 * size_of::<i32>() - 1) as u32)) as u32);
    }

    pub unsafe fn write_double(&self, mut value: f64) {
        // Warning: this uses host endianness.
        self.write_raw_bytes(value.p().cast(), size_of::<f64>());
    }

    pub unsafe fn write_one_byte_string(&self, chars: Vector<u8>) {
        self.write_varint_u32(chars.length() as u32);
        self.write_raw_bytes(chars.begin().cast(), chars.length() as usize * size_of::<u8>());
    }

    pub unsafe fn write_two_byte_string(&self, chars: Vector<u16>) {
        // Warning: this uses host endianness.
        self.write_varint_u32((chars.length() as usize).wrapping_mul(size_of::<u16>()) as u32);
        self.write_raw_bytes(chars.begin().cast(), (chars.length() as usize).wrapping_mul(size_of::<u16>()));
    }

    pub unsafe fn write_bigint_contents(&self, bigint: Tagged<BigInt>) {
        let bitfield = bigint.get_bitfield_for_serialization();
        let bytelength = BigInt::digits_byte_length_for_bitfield(bitfield);
        self.write_varint_u32(bitfield);
        let mut dest = Ptr::<u8>::null();
        if self.reserve_raw_bytes(bytelength).to(dest.p()) {
            bigint.serialize_digits(dest, bytelength);
        }
    }

    pub unsafe fn write_raw_bytes(&self, source: Ptr<rt::c_void>, length: usize) {
        let mut dest = Ptr::<u8>::null();
        if self.reserve_raw_bytes(length).to(dest.p()) && length > 0 {
            rt::memcpy(dest.cast::<rt::c_void>(), source, length);
        }
    }

    pub unsafe fn reserve_raw_bytes(&self, bytes: usize) -> Maybe<Ptr<u8>> {
        let old_size = self.buffer_size;
        let new_size = old_size.wrapping_add(bytes);
        if new_size > self.buffer_capacity {
            let mut ok = false;
            if !self.expand_buffer(new_size).to(ok.p()) {
                return nothing::<Ptr<u8>>();
            }
        }
        self.m().buffer_size = new_size;
        just(self.buffer.add(old_size))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Managing allocations of the internal buffer.
    pub unsafe fn expand_buffer(&self, required_capacity: usize) -> Maybe<bool> {
        rt::dcheck!(required_capacity > self.buffer_capacity);
        let requested_capacity = required_capacity.max(self.buffer_capacity.wrapping_mul(2)).wrapping_add(64);
        let mut provided_capacity: usize = 0;
        let new_buffer: Ptr<rt::c_void>;
        if !self.delegate.is_null() {
            new_buffer = self.delegate.dyn_reallocate_buffer_memory(
                self.buffer.cast(),
                requested_capacity,
                provided_capacity.p(),
            );
        } else {
            new_buffer = realloc(self.buffer.cast(), requested_capacity);
            provided_capacity = requested_capacity;
        }
        if !new_buffer.is_null() {
            rt::dcheck!(provided_capacity >= requested_capacity);
            self.m().buffer = new_buffer.cast();
            self.m().buffer_capacity = provided_capacity;
            just(true)
        } else {
            self.m().out_of_memory = true;
            nothing::<bool>()
        }
    }

    pub unsafe fn write_byte(&self, value: u8) {
        let mut dest = Ptr::<u8>::null();
        if self.reserve_raw_bytes(size_of::<u8>()).to(dest.p()) {
            *dest.m() = value;
        }
    }

    /// Publicly exposed wire format writing methods.
    /// These are intended for use within the delegate's write_host_object method.
    pub unsafe fn write_uint32(&self, value: u32) { self.write_varint_u32(value); }

    pub unsafe fn write_uint64(&self, value: usize) { self.write_varint_usize(value); }

    /// Returns the buffer, allocated via the delegate, and its size.
    /// Caller assumes ownership of the buffer.
    pub unsafe fn release(&self) -> pair<Ptr<u8>, usize> {
        let result = make_pair::<Ptr<Ptr<u8>>, Ptr<usize>, _, _, Ptr<u8>, usize>(self.buffer, self.buffer_size);
        self.m().buffer = Ptr::null();
        self.m().buffer_size = 0;
        self.m().buffer_capacity = 0;
        result
    }

    /// Marks an ArrayBuffer as havings its contents transferred out of band.
    /// Pass the corresponding JSArrayBuffer in the deserializing context to
    /// ValueDeserializer::transfer_array_buffer.
    pub unsafe fn transfer_array_buffer(&self, transfer_id: u32, array_buffer: DirectHandle<JSArrayBuffer>) {
        // DCHECK(!array_buffer_transfer_map.Find(array_buffer));
        // DCHECK(!array_buffer->is_shared());
        self.array_buffer_transfer_map
            .insert(DirectHandle::from_direct_handle_js_array_buffer(array_buffer), transfer_id);
    }

    /// Serializes a V8 object into the buffer.
    pub unsafe fn write_object(&self, object: DirectHandle<Object, Handle<Object>>) -> Maybe<bool> {
        // There is no sense in trying to proceed if we've previously run out of
        // memory. Bail immediately, as this likely implies that some write has
        // previously failed and so the buffer is corrupt.
        if self.out_of_memory {
            return self.throw_if_out_of_memory();
        }
        if is_smi_object(object.deref_object()) {
            self.write_smi(cast::<Smi, Object, _, _>(object.deref_object()));
            return self.throw_if_out_of_memory();
        }
        rt::dcheck!(is_heap_object(object.deref_object()));
        let instance_type =
            cast::<HeapObject, Object, _, TaggedHeapObject>(object.deref_object()).map().instance_type();
        match instance_type {
            instance_types::ODDBALL_TYPE => {
                self.write_oddball(cast::<Oddball, Object, _, _>(object.deref_object()));
                self.throw_if_out_of_memory()
            }
            instance_types::HEAP_NUMBER_TYPE => {
                self.write_heap_number(cast::<HeapNumber, Object, _, _>(object.deref_object()));
                self.throw_if_out_of_memory()
            }
            instance_types::BIGINT_TYPE => {
                self.write_bigint(cast::<BigInt, Object, _, _>(object.deref_object()));
                self.throw_if_out_of_memory()
            }
            instance_types::JS_TYPED_ARRAY_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                // Despite being JSReceivers, these have their wrapped buffer serialized
                // first. That makes this logic a little quirky, because it needs to
                // happen before we assign object IDs.
                // TODO(jbroman): It may be possible to avoid materializing a typed
                // array's buffer here.
                let view = cast::<JSArrayBufferView, Object, _, DirectHandle<JSArrayBufferView>>(object);
                if self.id_map.find(DirectHandle::from_direct_handle_js_array_buffer_view(view)).is_null()
                    && !self.treat_array_buffer_views_as_host_objects
                {
                    let buffer: DirectHandle<JSArrayBuffer> = if is_js_typed_array(instance_type) {
                        <DirectHandle<JSArrayBuffer>>::from_handle(
                            cast::<JSTypedArray, JSArrayBufferView, _, DirectHandle<JSTypedArray>>(view)
                                .get_buffer(self.isolate),
                        )
                    } else {
                        direct_handle_tagged::<JSArrayBuffer, _, Handle_2<JSArrayBuffer>>(
                            cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(view.buffer()),
                            self.isolate,
                        )
                    };
                    if !self
                        .write_js_receiver(DirectHandle::from_direct_handle_js_array_buffer(buffer))
                        .from_maybe(Ptr::to(&mut false))
                    {
                        return nothing::<bool>();
                    }
                }
                self.write_js_receiver(DirectHandle::from_direct_handle_js_array_buffer_view(view))
            }
            instance_types::WASM_CUSTOM_MAP_TYPE => {
                // Like WASM_STRUCT_TYPE in write_js_receiver: possibly shared, otherwise
                // not serializable.
                if HeapLayout::in_any_shared_space(cast::<HeapObject, Object, _, _>(object.deref_object())) {
                    return self.write_shared_object(cast::<HeapObject, Object, _, _>(object));
                }
                self.throw_data_clone_error_with_arg0(MessageTemplate::DataCloneError, object)
            }
            _ => {
                if is_string(instance_type) {
                    self.write_string(cast::<String, Object, _, _>(object));
                    self.throw_if_out_of_memory()
                } else if is_js_receiver(instance_type) {
                    self.write_js_receiver(cast::<JSReceiver, Object, _, _>(object))
                } else {
                    self.throw_data_clone_error_with_arg0(MessageTemplate::DataCloneError, object)
                }
            }
        }
    }

    /// Writing V8 objects of various kinds.
    pub unsafe fn write_oddball(&self, oddball: Tagged<Oddball>) {
        let tag: SerializationTag = match oddball.kind() {
            Oddball::UNDEFINED => serialization_tag::UNDEFINED,
            Oddball::FALSE => serialization_tag::FALSE,
            Oddball::TRUE => serialization_tag::TRUE,
            Oddball::NULL => serialization_tag::NULL,
            _ => unreachable!(),
        };
        self.write_tag(tag);
    }

    pub unsafe fn write_smi(&self, smi: TaggedSmi) {
        const { assert!(SMI_VALUE_SIZE <= 32, "Expected SMI <= 32 bits.") };
        self.write_tag(serialization_tag::INT32);
        self.write_zig_zag(smi.value());
    }

    pub unsafe fn write_heap_number(&self, number: Tagged<HeapNumber>) {
        self.write_tag(serialization_tag::DOUBLE);
        self.write_double(number.value());
    }

    pub unsafe fn write_bigint(&self, bigint: Tagged<BigInt>) {
        self.write_tag(serialization_tag::BIGINT);
        self.write_bigint_contents(bigint);
    }

    pub unsafe fn write_string(&self, mut string: DirectHandle<String>) {
        string = String::flatten_isolate_string_direct_handle(self.isolate, string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
        rt::dcheck!(flat.is_flat());
        if flat.is_one_byte() {
            let chars = flat.to_one_byte_vector();
            self.write_tag(serialization_tag::ONE_BYTE_STRING);
            self.write_one_byte_string(chars);
        } else if flat.is_two_byte() {
            let chars = flat.to_uc16_vector();
            let byte_length = (chars.length() as usize).wrapping_mul(size_of::<u16>()) as u32;
            // The existing reading code expects 16-byte strings to be aligned.
            if (self.buffer_size.wrapping_add(1).wrapping_add(bytes_needed_for_varint(byte_length)) & 1) != 0 {
                self.write_tag(serialization_tag::PADDING);
            }
            self.write_tag(serialization_tag::TWO_BYTE_STRING);
            self.write_two_byte_string(chars);
        } else {
            unreachable!();
        }
    }

    pub unsafe fn write_js_receiver(&self, receiver: DirectHandle<JSReceiver>) -> Maybe<bool> {
        // If the object has already been serialized, just write its ID.
        let find_result = self.id_map.find_or_insert(DirectHandle::from_direct_handle_js_receiver(receiver));
        if find_result.already_exists {
            self.write_tag(serialization_tag::OBJECT_REFERENCE);
            self.write_varint_u32((*find_result.entry).wrapping_sub(1));
            return self.throw_if_out_of_memory();
        }
        // Otherwise, allocate an ID for it.
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        *find_result.entry.m() = id.wrapping_add(1);
        // Eliminate callable and exotic objects, which should not be serialized.
        let instance_type = receiver.map().instance_type();
        if is_callable_heap_object(receiver.deref().base)
            || (is_special_receiver_instance_type(instance_type)
                && instance_type != instance_types::JS_SPECIAL_API_OBJECT_TYPE
                && instance_type != instance_types::WASM_STRUCT_TYPE
                && instance_type != instance_types::WASM_ARRAY_TYPE)
        {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::from_direct_handle_js_receiver(receiver),
            );
        }
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, nothing::<bool>());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        match instance_type {
            instance_types::JS_ARRAY_TYPE => return self.write_js_array(cast::<JSArray, JSReceiver, _, _>(receiver)),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_TYPE
            | instance_types::JS_PROMISE_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
            | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_SET_PROTOTYPE_TYPE
            | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
            | instance_types::JS_API_OBJECT_TYPE => {
                let js_object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
                let is_host_object = self.is_host_object(js_object);
                if is_host_object.is_nothing() {
                    return is_host_object;
                }
                if is_host_object.from_just() {
                    return self.write_host_object(js_object);
                } else {
                    return self.write_js_object(js_object);
                }
            }
            instance_types::JS_SPECIAL_API_OBJECT_TYPE => {
                return self.write_host_object(cast::<JSObject, JSReceiver, _, _>(receiver));
            }
            instance_types::JS_DATE_TYPE => {
                self.write_js_date(cast::<JSDate, JSReceiver, _, _>(receiver.deref()));
                return self.throw_if_out_of_memory();
            }
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                return self.write_js_primitive_wrapper(cast::<JSPrimitiveWrapper, JSReceiver, _, _>(receiver));
            }
            instance_types::JS_REG_EXP_TYPE => {
                self.write_js_regexp(cast::<JSRegExp, JSReceiver, _, _>(receiver));
                return self.throw_if_out_of_memory();
            }
            instance_types::JS_MAP_TYPE => return self.write_js_map(cast::<JSMap, JSReceiver, _, _>(receiver)),
            instance_types::JS_SET_TYPE => return self.write_js_set(cast::<JSSet, JSReceiver, _, _>(receiver)),
            instance_types::JS_ARRAY_BUFFER_TYPE => {
                return self.write_js_array_buffer(cast::<JSArrayBuffer, JSReceiver, _, _>(receiver));
            }
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
                return self.throw_data_clone_error(MessageTemplate::DataCloneErrorDetachedArrayBuffer);
            }
            instance_types::JS_TYPED_ARRAY_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                return self.write_js_array_buffer_view(cast::<JSArrayBufferView, JSReceiver, _, _>(receiver.deref()));
            }
            instance_types::JS_ERROR_TYPE => {
                let js_error = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
                let is_host_object = self.is_host_object(js_error);
                if is_host_object.is_nothing() {
                    return is_host_object;
                }
                if is_host_object.from_just() {
                    return self.write_host_object(js_error);
                }
                return self.write_js_error(js_error);
            }
            instance_types::WASM_MODULE_OBJECT_TYPE => {
                return self.write_wasm_module(cast::<WasmModuleObject, JSReceiver, _, _>(receiver));
            }
            instance_types::WASM_MEMORY_OBJECT_TYPE => {
                return self.write_wasm_memory(cast::<WasmMemoryObject, JSReceiver, _, _>(receiver));
            }
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => {
                if HeapLayout::in_any_shared_space(receiver.deref().base) {
                    return self.write_shared_object(DirectHandle::from_direct_handle_js_receiver(receiver));
                }
            }
            _ => {}
        }
        self.throw_data_clone_error_with_arg0(
            MessageTemplate::DataCloneError,
            DirectHandle::from_direct_handle_js_receiver(receiver),
        )
    }

    pub unsafe fn write_js_object(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        rt::dcheck!(!is_custom_elements_receiver_map(HeapObject::map(&object)));
        let can_serialize_fast =
            object.has_fast_properties() && *Ptr::to(&mut object.elements().ulength()).value_move() == 0;
        if !can_serialize_fast {
            return self.write_js_object_slow(object);
        }
        let map = <DirectHandle<Map>>::with_object(object.map(), self.isolate);
        self.write_tag(serialization_tag::BEGIN_JS_OBJECT);
        // Write out fast properties as long as they are only data properties and the
        // map doesn't change.
        let mut properties_written: u32 = 0;
        let mut map_changed = false;
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let key = <DirectHandle<Name>>::with_object(map.instance_descriptors().get_key(i), self.isolate);
                if !is_string_heap_object(key.deref().base) {
                    break 'next;
                }
                let details = map.instance_descriptors().get_details(i);
                if details.is_dont_enum() {
                    break 'next;
                }
                let mut value = DirectHandle::<Object, Handle<Object>>::new();
                if !map_changed {
                    map_changed = map.deref().base.base.ne(object.map().base.base);
                }
                if !map_changed && matches!(details.location(), PropertyLocation::Field) {
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                    let field_index = FieldIndex::for_details(map.deref(), details);
                    value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
                        object.raw_fast_property_at(field_index),
                        self.isolate,
                    ));
                } else {
                    // This logic should essentially match write_js_object_properties_slow.
                    // If the property is no longer found, do not serialize it.
                    // This could happen if a getter deleted the property.
                    rt::local!(
                        it = LookupIterator::construct(
                            self.isolate,
                            DirectHandle::from_direct_handle_js_object(object),
                            key,
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if !it.is_found() {
                        break 'next;
                    }
                    if !Object::get_property(it, false).to_handle_direct_handle_direct_handle_ptr(value.p()) {
                        return nothing::<bool>();
                    }
                }
                if !self.write_object(DirectHandle::from_direct_handle_name(key)).from_maybe(Ptr::to(&mut false))
                    || !self.write_object(value).from_maybe(Ptr::to(&mut false))
                {
                    return nothing::<bool>();
                }
                properties_written = properties_written.wrapping_add(1);
            }
            begin.inc();
        }
        self.write_tag(serialization_tag::END_JS_OBJECT);
        self.write_varint_u32(properties_written);
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_object_slow(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        self.write_tag(serialization_tag::BEGIN_JS_OBJECT);
        let mut keys = <DirectHandle<FixedArray>>::new();
        let mut properties_written: u32 = 0;
        if !KeyAccumulator::get_keys_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_object(object),
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::KeepNumbers,
            false,
            false,
        )
        .to_handle_direct_handle(keys.p())
            || !self.write_js_object_properties_slow(object, keys).to(properties_written.p())
        {
            return nothing::<bool>();
        }
        self.write_tag(serialization_tag::END_JS_OBJECT);
        self.write_varint_u32(properties_written);
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_array(&self, array: DirectHandle<JSArray>) -> Maybe<bool> {
        let mut length: u32 = 0;
        Object::to_array_length(array.length().base, length.p());
        // DCHECK(valid_length);
        // To keep things simple, for now we decide between dense and sparse
        // serialization based on elements kind. A more principled heuristic could
        // count the elements, but would need to take care to note which indices
        // existed (as only indices which were enumerable own properties at this point
        // should be serialized).
        let should_serialize_densely = array.has_fast_elements() && !array.has_holey_elements();
        if should_serialize_densely {
            rt::dcheck!(length <= FixedArray::MAX_LENGTH);
            self.write_tag(serialization_tag::BEGIN_DENSE_JS_ARRAY);
            self.write_varint_u32(length);
            let mut i: u32 = 0;
            // Fast paths. Note that PACKED_ELEMENTS in particular can bail due to the
            // structure of the elements changing.
            match array.get_elements_kind() {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements());
                    i = 0;
                    while i < length {
                        self.write_smi(cast::<Smi, Object, _, _>(elements.get(i)));
                        i += 1;
                    }
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => 'switch: {
                    // Elements are empty_fixed_array, not a FixedDoubleArray, if the array
                    // is empty. No elements to encode in this case anyhow.
                    if length == 0 {
                        break 'switch;
                    }
                    let elements =
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements());
                    i = 0;
                    while i < length {
                        self.write_tag(serialization_tag::DOUBLE);
                        self.write_double(elements.get_scalar(i));
                        i += 1;
                    }
                }
                ElementsKind::PACKED_ELEMENTS => {
                    let old_length =
                        DirectHandle::<Object, Handle<Object>>::with_object_object(array.length().base, self.isolate);
                    while i < length {
                        if array.length().ne(old_length.deref_object().base)
                            || !matches!(array.get_elements_kind(), ElementsKind::PACKED_ELEMENTS)
                        {
                            // Fall back to slow path.
                            break;
                        }
                        let mut element = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()).get(i),
                            self.isolate,
                        );
                        if !self.write_object(element).from_maybe(Ptr::to(&mut false)) {
                            return nothing::<bool>();
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            // If there are elements remaining, serialize them slowly.
            while i < length {
                'next: {
                    // Serializing the array's elements can have arbitrary side effects, so we
                    // cannot rely on still having fast elements, even if it did to begin
                    // with.
                    let mut element = DirectHandle::<Object, Handle<Object>>::new();
                    rt::local!(
                        it = LookupIterator::construct_with_index_and_lookup_start_object(
                            self.isolate,
                            DirectHandle::from_direct_handle_js_array(array),
                            i as usize,
                            DirectHandle::from_direct_handle_js_array(array),
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if !it.is_found() {
                        // This can happen in the case where an array that was originally dense
                        // became sparse during serialization. It's too late to switch to the
                        // sparse format, but we can mark the elements as absent.
                        self.write_tag(serialization_tag::THE_HOLE);
                        break 'next;
                    }
                    if !Object::get_property(it, false).to_handle_direct_handle_direct_handle_ptr(element.p())
                        || !self.write_object(element).from_maybe(Ptr::to(&mut false))
                    {
                        return nothing::<bool>();
                    }
                }
                i += 1;
            }
            let mut keys = <DirectHandle<FixedArray>>::new();
            if !KeyAccumulator::get_keys_isolate(
                self.isolate,
                DirectHandle::from_direct_handle_js_array(array),
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::KeepNumbers,
                false,
                true,
            )
            .to_handle_direct_handle(keys.p())
            {
                return nothing::<bool>();
            }
            let mut properties_written: u32 = 0;
            if !self
                .write_js_object_properties_slow(DirectHandle::from_direct_handle_js_array(array), keys)
                .to(properties_written.p())
            {
                return nothing::<bool>();
            }
            self.write_tag(serialization_tag::END_DENSE_JS_ARRAY);
            self.write_varint_u32(properties_written);
            self.write_varint_u32(length);
        } else {
            self.write_tag(serialization_tag::BEGIN_SPARSE_JS_ARRAY);
            self.write_varint_u32(length);
            let mut keys = <DirectHandle<FixedArray>>::new();
            let mut properties_written: u32 = 0;
            if !KeyAccumulator::get_keys_isolate(
                self.isolate,
                DirectHandle::from_direct_handle_js_array(array),
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::KeepNumbers,
                false,
                false,
            )
            .to_handle_direct_handle(keys.p())
                || !self
                    .write_js_object_properties_slow(DirectHandle::from_direct_handle_js_array(array), keys)
                    .to(properties_written.p())
            {
                return nothing::<bool>();
            }
            self.write_tag(serialization_tag::END_SPARSE_JS_ARRAY);
            self.write_varint_u32(properties_written);
            self.write_varint_u32(length);
        }
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_date(&self, date: Tagged<JSDate>) {
        self.write_tag(serialization_tag::DATE);
        self.write_double(date.value());
    }

    pub unsafe fn write_js_primitive_wrapper(&self, value: DirectHandle<JSPrimitiveWrapper>) -> Maybe<bool> {
        let inner_value = value.value().base;
        if is_true_object(inner_value) {
            self.write_tag(serialization_tag::TRUE_OBJECT);
        } else if is_false_object(inner_value) {
            self.write_tag(serialization_tag::FALSE_OBJECT);
        } else if is_number(inner_value) {
            self.write_tag(serialization_tag::NUMBER_OBJECT);
            self.write_double(Object::number_value_object(inner_value));
        } else if is_bigint(inner_value) {
            self.write_tag(serialization_tag::BIGINT_OBJECT);
            self.write_bigint_contents(cast::<BigInt, Object, _, _>(inner_value));
        } else if heap_object::is_string(inner_value) {
            self.write_tag(serialization_tag::STRING_OBJECT);
            self.write_string(direct_handle_tagged(
                cast::<String, Object, _, Tagged<String>>(inner_value),
                self.isolate,
            ));
        } else {
            rt::dcheck!(is_symbol(inner_value));
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::from_direct_handle_js_primitive_wrapper(value),
            );
        }
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_regexp(&self, regexp: DirectHandle<JSRegExp>) {
        self.write_tag(serialization_tag::REGEXP);
        self.write_string(direct_handle_tagged(
            regexp.source(IsolateForSandbox::from_isolate(self.isolate)),
            self.isolate,
        ));
        self.write_varint_u32(regexp.flags().to_mask_type());
    }

    pub unsafe fn write_js_map(&self, js_map: DirectHandle<JSMap>) -> Maybe<bool> {
        // First copy the key-value pairs, since getters could mutate them.
        let table = <DirectHandle<OrderedHashMap>>::with_object(
            cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(js_map.table()),
            self.isolate,
        );
        let length = table.number_of_elements().wrapping_mul(2);
        let entries = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw_table = table.deref();
        let raw_entries = entries.deref();
        let hash_table_hole = <Tagged<Hole>>::from_tagged_hash_table_hole(
            ReadOnlyRoots::from_isolate(self.isolate).hash_table_hole_value(),
        );
        let mut result_index: i32 = 0;
        let range = raw_table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let entry = begin.deref();
                let key = raw_table.key_at(entry);
                if key.eq(hash_table_hole.base.base) {
                    break 'next;
                }
                raw_entries.set_value(result_index as u32, key, DEFAULT_MODE);
                result_index = result_index.wrapping_add(1);
                raw_entries.set_value(result_index as u32, raw_table.value_at(entry), DEFAULT_MODE);
                result_index = result_index.wrapping_add(1);
            }
            begin.inc();
        }
        rt::dcheck!(result_index == length);
        // Then write it out.
        self.write_tag(serialization_tag::BEGIN_JS_MAP);
        for i in 0..length {
            if !self
                .write_object(direct_handle_tagged(entries.get(i as u32), self.isolate))
                .from_maybe(Ptr::to(&mut false))
            {
                return nothing::<bool>();
            }
        }
        self.write_tag(serialization_tag::END_JS_MAP);
        self.write_varint_u32(length as u32);
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_set(&self, js_set: DirectHandle<JSSet>) -> Maybe<bool> {
        // First copy the element pointers, since getters could mutate them.
        let table = <DirectHandle<OrderedHashSet>>::with_object(
            cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(js_set.table()),
            self.isolate,
        );
        let length = table.number_of_elements();
        let entries = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw_table = table.deref();
        let raw_entries = entries.deref();
        let hash_table_hole = <Tagged<Hole>>::from_tagged_hash_table_hole(
            ReadOnlyRoots::from_isolate(self.isolate).hash_table_hole_value(),
        );
        let mut result_index: i32 = 0;
        let range = raw_table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let entry = begin.deref();
                let key = raw_table.key_at(entry);
                if key.eq(hash_table_hole.base.base) {
                    break 'next;
                }
                raw_entries.set_value(result_index as u32, key, DEFAULT_MODE);
                result_index = result_index.wrapping_add(1);
            }
            begin.inc();
        }
        rt::dcheck!(result_index == length);
        // Then write it out.
        self.write_tag(serialization_tag::BEGIN_JS_SET);
        for i in 0..length {
            if !self
                .write_object(direct_handle_tagged(entries.get(i as u32), self.isolate))
                .from_maybe(Ptr::to(&mut false))
            {
                return nothing::<bool>();
            }
        }
        self.write_tag(serialization_tag::END_JS_SET);
        self.write_varint_u32(length as u32);
        self.throw_if_out_of_memory()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn write_js_array_buffer(&self, array_buffer: DirectHandle<JSArrayBuffer>) -> Maybe<bool> {
        if *array_buffer.is_shared().to_ref() {
            if self.delegate.is_null() {
                return self.throw_data_clone_error_with_arg0(
                    MessageTemplate::DataCloneError,
                    DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                );
            }
            let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
            let index = self.delegate.dyn_get_shared_array_buffer_id(v8_isolate, Utils::to_local_shared(array_buffer));
            let isolate = self.isolate;
            if isolate.has_exception() {
                return nothing::<bool>();
            }
            self.write_tag(serialization_tag::SHARED_ARRAY_BUFFER);
            self.write_varint_u32(index.from_just());
            // SharedArrayBuffers that are actually WebAssembly memories need special
            // handling because they have metadata that may diverge from their
            // BackingStore's.
            //
            // These are handled by also serializing/deserializing their corresponding
            // WebAssembly.Memory object.
            //
            // See comment for WasmMemoryObject::fix_up_resizable_array_buffer for details.
            rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
            if backing_store.to_bool() && backing_store.is_wasm_memory() {
                // DCHECK_EQ(backing_store->is_resizable_by_js().value(), !backing_store->is_shared() &&
                //     array_buffer->is_resizable_by_js());
                if *array_buffer.is_resizable_by_js().to_ref() {
                    let memory = Object::get_property_isolate(
                        self.isolate,
                        DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::from_handle_symbol(self.isolate.factory().array_buffer_wasm_memory_symbol()),
                    )
                    .to_handle_checked_2();
                    check!(is_wasm_memory_object(memory.deref_object()), c"IsWasmMemoryObject(*memory)");
                    self.write_varint_u8(wasm_memory_array_buffer_tag::RESIZABLE);
                    if !self
                        .write_js_receiver(DirectHandle::from_handle(
                            cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(memory),
                        ))
                        .from_maybe(Ptr::to(&mut false))
                    {
                        return nothing::<bool>();
                    }
                } else {
                    self.write_varint_u8(wasm_memory_array_buffer_tag::FIXED_LENGTH);
                    self.write_varint_usize(array_buffer.byte_length());
                }
            }
            return self.throw_if_out_of_memory();
        }
        let transfer_entry =
            self.array_buffer_transfer_map.find(DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
        if !transfer_entry.is_null() {
            self.write_tag(serialization_tag::ARRAY_BUFFER_TRANSFER);
            self.write_varint_u32(*transfer_entry);
            return self.throw_if_out_of_memory();
        }
        if array_buffer.was_detached() {
            return self.throw_data_clone_error(MessageTemplate::DataCloneErrorDetachedArrayBuffer);
        }
        let byte_length = array_buffer.byte_length();
        if byte_length > u32::MAX as usize {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
            );
        }
        let is_resizable = array_buffer.is_resizable_by_js();
        if *is_resizable.to_ref() {
            self.write_tag(serialization_tag::RESIZABLE_ARRAY_BUFFER);
            self.write_varint_usize(byte_length);
            self.write_varint_usize(array_buffer.max_byte_length());
            self.write_raw_bytes(array_buffer.backing_store(), byte_length);
            return self.throw_if_out_of_memory();
        }
        if array_buffer.is_immutable() {
            if matches!(self.share_immutable_array_buffer, SharedImmutableArrayBufferMode::Enabled)
                && V8_FLAGS.js_postmessage_share_immutable_arraybuffer.to_value()
            {
                rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
                // DCHECK_IMPLIES(!backing_store, byte_length == 0);
                if backing_store.to_bool() {
                    let it = find_ptr_wrap_iter_3(
                        self.shared_immutable_backing_stores.begin_mut(),
                        self.shared_immutable_backing_stores.end_mut(),
                        backing_store.p(),
                    );
                    let id: u32;
                    if !eq_wrap_iter(it, self.shared_immutable_backing_stores.end_mut()) {
                        id = sub_wrap_iter(it, self.shared_immutable_backing_stores.begin_mut()) as u32;
                    } else {
                        id = self.shared_immutable_backing_stores.size() as u32;
                        self.shared_immutable_backing_stores.push_back_copy_7(backing_store.p());
                    }
                    self.write_tag(serialization_tag::SHARED_IMMUTABLE_ARRAY_BUFFER);
                    self.write_varint_u32(id);
                    return self.throw_if_out_of_memory();
                }
            }
            self.write_tag(serialization_tag::IMMUTABLE_ARRAY_BUFFER);
        } else {
            self.write_tag(serialization_tag::ARRAY_BUFFER);
        }
        self.write_varint_usize(byte_length);
        self.write_raw_bytes(array_buffer.backing_store(), byte_length);
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_array_buffer_view(&self, view: Tagged<JSArrayBufferView>) -> Maybe<bool> {
        if self.treat_array_buffer_views_as_host_objects {
            return self.write_host_object(DirectHandle::from_direct_handle_js_array_buffer_view(
                direct_handle_tagged(view, self.isolate),
            ));
        }
        self.write_tag(serialization_tag::ARRAY_BUFFER_VIEW);
        let mut tag = array_buffer_view_tag::INT8_ARRAY;
        if is_js_typed_array_heap_object(view.base) {
            if cast::<JSTypedArray, JSArrayBufferView, _, Tagged<JSTypedArray>>(view).is_out_of_bounds() {
                return self.throw_data_clone_error_with_arg0(
                    MessageTemplate::DataCloneError,
                    DirectHandle::from_direct_handle_js_array_buffer_view(direct_handle_tagged(view, self.isolate)),
                );
            }
            match cast::<JSTypedArray, JSArrayBufferView, _, Tagged<JSTypedArray>>(view).type_() {
                EXTERNAL_UINT8_ARRAY => {
                    tag = array_buffer_view_tag::UINT8_ARRAY;
                }
                EXTERNAL_INT8_ARRAY => {
                    tag = array_buffer_view_tag::INT8_ARRAY;
                }
                EXTERNAL_UINT16_ARRAY => {
                    tag = array_buffer_view_tag::UINT16_ARRAY;
                }
                EXTERNAL_INT16_ARRAY => {
                    tag = array_buffer_view_tag::INT16_ARRAY;
                }
                EXTERNAL_UINT32_ARRAY => {
                    tag = array_buffer_view_tag::UINT32_ARRAY;
                }
                EXTERNAL_INT32_ARRAY => {
                    tag = array_buffer_view_tag::INT32_ARRAY;
                }
                EXTERNAL_BIG_UINT64_ARRAY => {
                    tag = array_buffer_view_tag::BIG_UINT64_ARRAY;
                }
                EXTERNAL_BIGINT64_ARRAY => {
                    tag = array_buffer_view_tag::BIGINT64_ARRAY;
                }
                EXTERNAL_UINT8_CLAMPED_ARRAY => {
                    tag = array_buffer_view_tag::UINT8_CLAMPED_ARRAY;
                }
                EXTERNAL_FLOAT32_ARRAY => {
                    tag = array_buffer_view_tag::FLOAT32_ARRAY;
                }
                EXTERNAL_FLOAT64_ARRAY => {
                    tag = array_buffer_view_tag::FLOAT64_ARRAY;
                }
                EXTERNAL_FLOAT16_ARRAY => {
                    tag = array_buffer_view_tag::FLOAT16_ARRAY;
                }
                _ => {}
            }
        } else {
            // DCHECK(is_js_data_view_or_rab_gsab_data_view(view));
            if is_js_rab_gsab_data_view_heap_object(view.base)
                && cast::<JSRabGsabDataView, JSArrayBufferView, _, Tagged<JSRabGsabDataView>>(view).is_out_of_bounds()
            {
                return self.throw_data_clone_error_with_arg0(
                    MessageTemplate::DataCloneError,
                    DirectHandle::from_direct_handle_js_array_buffer_view(direct_handle_tagged(view, self.isolate)),
                );
            }
            tag = array_buffer_view_tag::DATA_VIEW;
        }
        self.write_varint_u8(tag);
        self.write_varint_usize(view.byte_offset());
        self.write_varint_usize(view.byte_length());
        let flags = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(view.is_length_tracking())
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(view.is_backed_by_rab());
        self.write_varint_u32(flags);
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_js_error(&self, error: DirectHandle<JSObject>) -> Maybe<bool> {
        let mut stack = DirectHandle::<Object, Handle<Object>>::new();
        let mut message_desc = PropertyDescriptor::new();
        let message_found = JSReceiver::get_own_property_descriptor_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_object(error),
            DirectHandle::from_handle_internalized_string(self.isolate.factory().message_string()),
            message_desc.p(),
        );
        maybe_return!(message_found, nothing::<bool>());
        let mut cause_desc = PropertyDescriptor::new();
        let cause_found = JSReceiver::get_own_property_descriptor_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_object(error),
            DirectHandle::from_handle_internalized_string(self.isolate.factory().cause_string()),
            cause_desc.p(),
        );
        self.write_tag(serialization_tag::ERROR);
        let mut name_object = DirectHandle::<Object, Handle<Object>>::new();
        if !JSReceiver::get_property_str(self.isolate, DirectHandle::from_direct_handle_js_object(error), c"name".p())
            .to_handle_direct_handle_direct_handle_ptr(name_object.p())
        {
            return nothing::<bool>();
        }
        let mut name = <DirectHandle<String>>::new();
        if !Object::to_string_object_direct_handle(self.isolate, name_object).to_handle(name.p()) {
            return nothing::<bool>();
        }
        if name.is_one_byte_equal_to(string_view::of(c"EvalError")) {
            self.write_varint_u8(error_tag::EVAL_ERROR_PROTOTYPE);
        } else if name.is_one_byte_equal_to(string_view::of(c"RangeError")) {
            self.write_varint_u8(error_tag::RANGE_ERROR_PROTOTYPE);
        } else if name.is_one_byte_equal_to(string_view::of(c"ReferenceError")) {
            self.write_varint_u8(error_tag::REFERENCE_ERROR_PROTOTYPE);
        } else if name.is_one_byte_equal_to(string_view::of(c"SyntaxError")) {
            self.write_varint_u8(error_tag::SYNTAX_ERROR_PROTOTYPE);
        } else if name.is_one_byte_equal_to(string_view::of(c"TypeError")) {
            self.write_varint_u8(error_tag::TYPE_ERROR_PROTOTYPE);
        } else if name.is_one_byte_equal_to(string_view::of(c"URIError")) {
            self.write_varint_u8(error_tag::URI_ERROR_PROTOTYPE);
        } else {
            // The default prototype in the deserialization side is Error.prototype, so
            // we don't have to do anything here.
        }
        if message_found.from_just() && PropertyDescriptor::is_data_descriptor(message_desc.p()) {
            let mut message = <DirectHandle<String>>::new();
            if !Object::to_string_js_any_handle(self.isolate, message_desc.value()).to_handle_direct_handle(message.p())
            {
                return nothing::<bool>();
            }
            self.write_varint_u8(error_tag::MESSAGE);
            self.write_string(message);
        }
        if !Object::get_property_isolate(
            self.isolate,
            DirectHandle::from_direct_handle_js_object(error),
            DirectHandle::from_handle_internalized_string(self.isolate.factory().stack_string()),
        )
        .to_handle_direct_handle_direct_handle_ptr(stack.p())
        {
            return nothing::<bool>();
        }
        if heap_object::is_string(stack.deref_object()) {
            self.write_varint_u8(error_tag::STACK);
            self.write_string(cast::<String, Object, _, _>(stack));
        }
        // The {cause} can self-reference the error. We add at the end, so that we can
        // create the Error first when deserializing.
        if cause_found.from_just() && PropertyDescriptor::is_data_descriptor(cause_desc.p()) {
            let cause = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(cause_desc.value());
            self.write_varint_u8(error_tag::CAUSE);
            if !self.write_object(cause).from_maybe(Ptr::to(&mut false)) {
                return nothing::<bool>();
            }
        }
        self.write_varint_u8(error_tag::END);
        self.throw_if_out_of_memory()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn write_wasm_module(&self, object: DirectHandle<WasmModuleObject>) -> Maybe<bool> {
        if self.delegate.is_null() {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_module_object(object),
            );
        }
        let transfer_id = self
            .delegate
            .dyn_get_wasm_module_transfer_id(self.isolate.cast(), Utils::to_local_wasm_module_object(object));
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        let mut id: u32 = 0;
        if transfer_id.to(id.p()) {
            self.write_tag(serialization_tag::WASM_MODULE_TRANSFER);
            self.write_varint_u32(id);
            return just(true);
        }
        self.throw_if_out_of_memory()
    }

    pub unsafe fn write_wasm_memory(&self, object: DirectHandle<WasmMemoryObject>) -> Maybe<bool> {
        let shared_ab = WasmMemoryObject::get_array_buffer(self.isolate, object);
        if !*shared_ab.is_shared().to_ref() {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::from_direct_handle_wasm_memory_object(object),
            );
        }
        self.write_tag(serialization_tag::WASM_MEMORY_TRANSFER);
        self.write_zig_zag(object.maximum_pages());
        self.write_byte(if object.is_memory64() { 1i32 } else { 0i32 } as u8);
        self.write_js_receiver(DirectHandle::from_direct_handle_js_array_buffer(shared_ab))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn write_shared_object(&self, object: DirectHandle<HeapObject>) -> Maybe<bool> {
        if self.delegate.is_null() || !self.isolate.has_shared_space() {
            return self.throw_data_clone_error_with_arg0(
                MessageTemplate::DataCloneError,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(object),
            );
        }
        rt::dcheck!(is_shared(TaggedObject::from_tagged_impl(object.deref_heap_object().base)));
        // The first time a shared object is serialized, a new conveyor is made. This
        // conveyor is used for every shared object in this serialization and
        // subsequent deserialization sessions. The embedder owns the lifetime of the
        // conveyor.
        if self.shared_object_conveyor.is_null() {
            let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
            rt::object!(v8_conveyor = SharedValueConveyor::construct(v8_isolate));
            self.m().shared_object_conveyor = v8_conveyor.private.get();
            if !self.delegate.dyn_adopt_shared_value_conveyor(v8_isolate, v8_conveyor) {
                self.m().shared_object_conveyor = Ptr::null();
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return nothing::<bool>();
                }
                return nothing::<bool>();
            }
        }
        self.write_tag(serialization_tag::SHARED_OBJECT);
        self.write_varint_u32(self.shared_object_conveyor.persist(object.deref_heap_object()));
        self.throw_if_out_of_memory()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn write_host_object(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        self.write_tag(serialization_tag::HOST_OBJECT);
        if self.delegate.is_null() {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate
                        .factory()
                        .new_error_js_function_js_object(
                            DirectHandle::from_handle(self.isolate.error_function()),
                            MessageTemplate::DataCloneError,
                            object,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
        self.delegate.dyn_write_host_object(v8_isolate, Utils::to_local_js_object(object));
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        // DCHECK(!result.is_nothing());
        // DCHECK(result.to_checked());
        self.throw_if_out_of_memory()
    }

    /// Reads the specified keys from the object and writes key-value pairs to the
    /// buffer. Returns the number of keys actually written, which may be smaller
    /// if some keys are not own properties when accessed.
    pub unsafe fn write_js_object_properties_slow(
        &self,
        object: DirectHandle<JSObject>,
        keys: DirectHandle<FixedArray>,
    ) -> Maybe<u32> {
        let mut properties_written: u32 = 0;
        let length = *Ptr::to(&mut keys.ulength()).value_move();
        for i in 0..length {
            let key = DirectHandle::<Object, Handle<Object>>::with_object_object(keys.get(i), self.isolate);
            rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(self.isolate, key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_object(object),
                    *lookup_key,
                    LookupIteratorConfiguration::OWN
                )
            );
            let mut value = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_property(it, false).to_handle_direct_handle_direct_handle_ptr(value.p()) {
                return nothing::<u32>();
            }
            // If the property is no longer found, do not serialize it.
            // This could happen if a getter deleted the property.
            if !it.is_found() {
                continue;
            }
            if !self.write_object(key).from_maybe(Ptr::to(&mut false))
                || !self.write_object(value).from_maybe(Ptr::to(&mut false))
            {
                return nothing::<u32>();
            }
            properties_written = properties_written.wrapping_add(1);
        }
        just_copy(properties_written)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_host_object(&self, js_object: DirectHandle<JSObject>) -> Maybe<bool> {
        if !self.has_custom_host_objects {
            return just(JSObject::get_embedder_field_count_with_map(js_object.map()) != 0);
        }
        rt::dcheck!(!self.delegate.is_null());
        let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
        let result = self.delegate.dyn_is_host_object(v8_isolate, Utils::to_local_js_object(js_object));
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        // DCHECK(!result.is_nothing());
        if self.out_of_memory {
            return self.throw_if_out_of_memory();
        }
        result
    }

    pub unsafe fn throw_if_out_of_memory(&self) -> Maybe<bool> {
        if self.out_of_memory {
            return self.throw_data_clone_error(MessageTemplate::DataCloneErrorOutOfMemory);
        }
        just(true)
    }

    /// Asks the delegate to handle an error that occurred during data cloning, by
    /// throwing an exception appropriate for the host.
    #[inline(never)]
    pub unsafe fn throw_data_clone_error(&self, template_index: MessageTemplate) -> Maybe<bool> {
        self.throw_data_clone_error_with_arg0(template_index, DirectHandle::new())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn throw_data_clone_error_with_arg0(
        &self,
        index: MessageTemplate,
        arg0: DirectHandle<Object, Handle<Object>>,
    ) -> Maybe<bool> {
        let message: DirectHandle<String> = {
            let mut t = rt::room!([DirectHandle<Object, Handle<Object>>; 1]);
            MessageFormatter::format(
                self.isolate,
                index,
                if arg0.is_null() {
                    Vector::<DirectHandle<Object, Handle<Object>>>::new()
                } else {
                    t = [arg0];
                    vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::of(
                        t.p().raw(),
                    ))
                },
            )
        };
        if !self.delegate.is_null() {
            self.delegate.throw_data_clone_error(Utils::to_local_string(message));
        } else {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate
                        .factory()
                        .new_error_js_function_string(
                            DirectHandle::from_handle(self.isolate.error_function()),
                            message,
                            DirectHandle::new(),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
        }
        nothing::<bool>()
    }
}

impl ValueDeserializer {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, data: Vector<u8>, delegate: Ptr<ValueDeserializerDelegate>) {
        self.m().isolate = isolate;
        self.m().delegate = delegate;
        self.m().position = data.begin();
        self.m().end = data.end();
        self.m().version = 0;
        self.m().next_id = 0;
        self.m().version_13_broken_data_mode = false;
        self.m().suppress_deserialization_errors = false;
        self.m().id_map = Handle_2::from_handle_read_only(
            isolate.global_handles().create_fixed_array(ReadOnlyRoots::from_isolate(self.isolate).empty_fixed_array()),
        );
        self.m().array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::new();
        self.m().shared_object_conveyor = Ptr::null();
        self.m().shared_immutable_backing_stores = VectorBackingStore_2::new();
    }

    pub unsafe fn construct_str(&self, isolate: Ptr<Isolate>, data: Ptr<u8>, size: usize) {
        self.m().isolate = isolate;
        self.m().delegate = Ptr::null();
        self.m().position = data;
        self.m().end = data.add(size);
        self.m().version = 0;
        self.m().next_id = 0;
        self.m().version_13_broken_data_mode = false;
        self.m().suppress_deserialization_errors = false;
        self.m().id_map = Handle_2::from_handle_read_only(
            isolate.global_handles().create_fixed_array(ReadOnlyRoots::from_isolate(self.isolate).empty_fixed_array()),
        );
        self.m().array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::new();
        self.m().shared_object_conveyor = Ptr::null();
        self.m().shared_immutable_backing_stores = VectorBackingStore_2::new();
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.position <= self.end);
        GlobalHandles::destroy_with_location(self.id_map.base.location());
        let mut transfer_map_handle = Handle::<Object>::new();
        if self.array_buffer_transfer_map.to_handle_3::<_, Handle_2<SimpleNumberDictionary>>(transfer_map_handle.p()) {
            GlobalHandles::destroy_with_location(transfer_map_handle.location());
        }
        self.shared_immutable_backing_stores.destroy_2();
    }

    /// Runs version detection logic, which may fail if the format is invalid.
    pub unsafe fn read_header(&self) -> Maybe<bool> {
        if self.position < self.end && *self.position == serialization_tag::VERSION {
            self.read_tag().to_checked();
            if !self.read_varint_loop_u32().to(self.version.p()) || self.version > LATEST_VERSION {
                self.isolate.throw(
                    TaggedObject::from_tagged_impl(
                        self.isolate
                            .factory()
                            .new_error(MessageTemplate::DataCloneDeserializationVersionError)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
        }
        just(true)
    }

    /// Reading the wire format.
    pub unsafe fn peek_tag(&self) -> Maybe<u8> {
        let mut peek_position = self.position;
        let mut tag: SerializationTag = 0;
        loop {
            if peek_position >= self.end {
                return nothing::<SerializationTag>();
            }
            tag = *peek_position;
            peek_position = peek_position.add(1);
            if tag != serialization_tag::PADDING {
                break;
            }
        }
        just_copy(tag)
    }

    pub unsafe fn consume_tag(&self, peeked_tag: SerializationTag) {
        self.read_tag().to_checked();
        // DCHECK(actual_tag == peeked_tag);
    }

    pub unsafe fn read_tag(&self) -> Maybe<u8> {
        let mut tag: SerializationTag = 0;
        loop {
            if self.position >= self.end {
                return nothing::<SerializationTag>();
            }
            tag = *self.position;
            self.m().position = self.position.add(1);
            if tag != serialization_tag::PADDING {
                break;
            }
        }
        just_copy(tag)
    }

    #[inline(always)]
    pub unsafe fn read_varint_u8(&self) -> Maybe<u8> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<u8>() > 4 {
            return self.read_varint_loop_u8();
        }
        let max_read_position = self.position.add(size_of::<u8>()).add(1);
        if max_read_position >= self.end {
            return self.read_varint_loop_u8();
        }
        let mut value: u8 = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than read_varint_loop.
        if 0 < size_of::<u8>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= byte;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= byte & 0x7F;
            }
        }
        if 7 < size_of::<u8>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= byte << 7;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= (byte & 0x7F) << 7;
            }
        }
        if 14 < size_of::<u8>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 14) as u8;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 14) as u8;
            }
        }
        if 21 < size_of::<u8>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 21) as u8;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 21) as u8;
            }
        }
        if 28 < size_of::<u8>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 28) as u8;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 28) as u8;
            }
        }
        // EXIT_DCHECK();
        // EXIT_DCHECK();
        // EXIT_DCHECK();
        just_copy(value)
    }

    #[inline(always)]
    pub unsafe fn read_varint_u32(&self) -> Maybe<u32> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<u32>() > 4 {
            return self.read_varint_loop_u32();
        }
        let max_read_position = self.position.add(size_of::<u32>()).add(1);
        if max_read_position >= self.end {
            return self.read_varint_loop_u32();
        }
        let mut value: u32 = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than read_varint_loop.
        if 0 < size_of::<u32>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= byte as u32;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= (byte & 0x7F) as u32;
            }
        }
        if 7 < size_of::<u32>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 7;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 7;
            }
        }
        if 14 < size_of::<u32>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 14;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 14;
            }
        }
        if 21 < size_of::<u32>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 21;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 21;
            }
        }
        if 28 < size_of::<u32>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 28;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 28;
            }
        }
        // EXIT_DCHECK();
        // EXIT_DCHECK();
        // EXIT_DCHECK();
        just_copy(value)
    }

    #[inline(always)]
    pub unsafe fn read_varint_usize(&self) -> Maybe<usize> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<usize>() > 4 {
            return self.read_varint_loop_usize();
        }
        let max_read_position = self.position.add(size_of::<usize>()).add(1);
        if max_read_position >= self.end {
            return self.read_varint_loop_usize();
        }
        let mut value: usize = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than read_varint_loop.
        if 0 < size_of::<usize>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= byte as usize;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= (byte & 0x7F) as usize;
            }
        }
        if 7 < size_of::<usize>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 7;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 7;
            }
        }
        if 14 < size_of::<usize>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 14;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 14;
            }
        }
        if 21 < size_of::<usize>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 21;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 21;
            }
        }
        if 28 < size_of::<usize>() * 8 {
            let byte = *self.position;
            self.m().position = self.position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 28;
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                // EXIT_DCHECK();
                return just_copy(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 28;
            }
        }
        // EXIT_DCHECK();
        // EXIT_DCHECK();
        // EXIT_DCHECK();
        just_copy(value)
    }

    #[inline(never)]
    pub unsafe fn read_varint_loop_u8(&self) -> Maybe<u8> {
        let mut value: u8 = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if self.position >= self.end {
                return nothing::<u8>();
            }
            let byte = *self.position;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<u8>() * 8 {
                value |= ((byte & 0x7F) as i32).wrapping_shl(shift) as u8;
                shift = shift.wrapping_add(7);
            } else {
                return just_copy(value);
            }
            self.m().position = self.position.add(1);
            if !has_another_byte {
                break;
            }
        }
        just_copy(value)
    }

    #[inline(never)]
    pub unsafe fn read_varint_loop_u32(&self) -> Maybe<u32> {
        let mut value: u32 = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if self.position >= self.end {
                return nothing::<u32>();
            }
            let byte = *self.position;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<u32>() * 8 {
                value |= ((byte & 0x7F) as u32).wrapping_shl(shift);
                shift = shift.wrapping_add(7);
            } else {
                return just_copy(value);
            }
            self.m().position = self.position.add(1);
            if !has_another_byte {
                break;
            }
        }
        just_copy(value)
    }

    #[inline(never)]
    pub unsafe fn read_varint_loop_usize(&self) -> Maybe<usize> {
        let mut value: usize = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if self.position >= self.end {
                return nothing::<usize>();
            }
            let byte = *self.position;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<usize>() * 8 {
                value |= ((byte & 0x7F) as usize).wrapping_shl(shift);
                shift = shift.wrapping_add(7);
            } else {
                return just_copy(value);
            }
            self.m().position = self.position.add(1);
            if !has_another_byte {
                break;
            }
        }
        just_copy(value)
    }

    pub unsafe fn read_zig_zag(&self) -> Maybe<i32> {
        // Writes a signed integer as a varint using ZigZag encoding (i.e. 0 is
        // encoded as 0, -1 as 1, 1 as 2, -2 as 3, and so on).
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        let mut unsigned_value: u32 = 0;
        if !self.read_varint_u32().to(unsigned_value.p()) {
            return nothing::<i32>();
        }
        just((unsigned_value >> 1) as i32 ^ -((unsigned_value & 1) as i32))
    }

    pub unsafe fn read_double(&self) -> Maybe<f64> {
        // Warning: this uses host endianness.
        if size_of::<f64>() > rt::ptr_diff(self.end, self.position) as u32 as usize {
            return nothing::<f64>();
        }
        let mut value: f64 = self.position.cast::<f64>().read_unaligned();
        self.m().position = self.position.add(size_of::<f64>());
        if isnan_f64(value) {
            value = f64::NAN;
        }
        just_copy(value)
    }

    pub unsafe fn read_raw_bytes(&self, size: usize) -> Maybe<Vector<u8>> {
        if size > rt::ptr_diff(self.end, self.position) as usize {
            return nothing::<Vector<u8>>();
        }
        let start = self.position;
        self.m().position = self.position.add(size);
        just(Vector::with_data(start, size))
    }

    pub unsafe fn read_raw_two_bytes(&self, size: usize) -> Maybe<Vector<u16>> {
        if !is_aligned_usize_i32(self.position.raw() as usize, 2)
            || size > rt::ptr_diff(self.end, self.position) as usize
            || size % size_of::<u16>() != 0
        {
            return nothing::<Vector<u16>>();
        }
        let start = self.position.cast::<u16>();
        self.m().position = self.position.add(size);
        just(Vector::with_data(start, size / size_of::<u16>()))
    }

    pub unsafe fn read_byte(&self, value: Ptr<u8>) -> bool {
        if (rt::ptr_diff(self.end, self.position) as usize) < size_of::<u8>() {
            return false;
        }
        *value.m() = *self.position;
        self.m().position = self.position.add(1);
        true
    }

    /// Publicly exposed wire format writing methods.
    /// These are intended for use within the delegate's write_host_object method.
    pub unsafe fn read_uint32(&self, value: Ptr<u32>) -> bool { self.read_varint_u32().to(value) }

    pub unsafe fn read_uint64(&self, value: Ptr<usize>) -> bool { self.read_varint_usize().to(value) }

    /// Read value as uint64_t and check that it fits into size_t.
    pub unsafe fn read_size_t(&self, value: Ptr<usize>) -> bool {
        let mut value64: usize = 0;
        if !self.read_varint_usize().to(value64.p()) || value64 > usize::MAX {
            return false;
        }
        *value.m() = value64;
        true
    }

    pub unsafe fn read_double_with_value(&self, value: Ptr<f64>) -> bool { self.read_double().to(value) }

    pub unsafe fn read_raw_bytes_with_data(&self, length: usize, data: Ptr<Ptr<rt::c_void>>) -> bool {
        if length > rt::ptr_diff(self.end, self.position) as usize {
            return false;
        }
        *data.m() = self.position.cast();
        self.m().position = self.position.add(length);
        true
    }

    /// Accepts the array buffer corresponding to the one passed previously to
    /// ValueSerializer::transfer_array_buffer.
    pub unsafe fn transfer_array_buffer(&self, transfer_id: u32, array_buffer: DirectHandle<JSArrayBuffer>) {
        if self.array_buffer_transfer_map.is_null() {
            self.m().array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::from_handle(
                self.isolate.global_handles().create(
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::make(
                        self.isolate,
                        0,
                        AllocationType::Young,
                        MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                    )
                    .deref(),
                ),
            );
        }
        let dictionary = self.array_buffer_transfer_map.to_handle_checked();
        let new_dictionary = <DirectHandle<SimpleNumberDictionary>>::from_handle(SimpleNumberDictionary::set(
            self.isolate,
            dictionary,
            transfer_id,
            DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
        ));
        if !new_dictionary.is_identical_to(dictionary) {
            GlobalHandles::destroy_with_location(dictionary.base.location());
            self.m().array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::from_handle(
                self.isolate.global_handles().create(new_dictionary.deref()),
            );
        }
    }

    /// Deserializes a V8 object from the buffer.
    pub unsafe fn read_object_wrapper(&self) -> MaybeDirectHandle<Object> {
        // We had a bug which produced invalid version 13 data (see
        // crbug.com/1284506). This compatibility mode tries to first read the data
        // normally, and if it fails, and the version is 13, tries to read the broken
        // format.
        let original_position = self.position;
        self.m().suppress_deserialization_errors = true;
        let mut result = self.read_object();
        // The deserialization code doesn't throw errors for invalid data. It throws
        // errors for stack overflows, though, and in that case we won't retry.
        if result.is_null() && self.version == 13 && !self.isolate.has_exception() {
            self.m().version_13_broken_data_mode = true;
            self.m().position = original_position;
            result = self.read_object();
        }
        if result.is_null() && !self.isolate.has_exception() {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_error(MessageTemplate::DataCloneDeserializationError).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
        }
        result
    }

    pub unsafe fn read_object(&self) -> MaybeDirectHandle<Object> {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate));
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, MaybeDirectHandle::<Object>::new());
        let mut result = self.read_object_internal();
        // ArrayBufferView is special in that it consumes the value before it, even
        // after format version 0.
        let mut object = DirectHandle::<Object, Handle<Object>>::new();
        let mut tag: SerializationTag = 0;
        if result.to_handle_direct_handle_ptr(object.p())
            && is_js_array_buffer(object.deref_object())
            && self.peek_tag().to(tag.p())
            && tag == serialization_tag::ARRAY_BUFFER_VIEW
        {
            self.consume_tag(serialization_tag::ARRAY_BUFFER_VIEW);
            result = MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_array_buffer_view(cast::<
                JSArrayBuffer,
                Object,
                _,
                _,
            >(
                object
            )));
        }
        if result.is_null() && !self.suppress_deserialization_errors && !self.isolate.has_exception() {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_error(MessageTemplate::DataCloneDeserializationError).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
        }
        result
    }

    /// Like ReadObject, but skips logic for special cases in simulating the
    /// "stack machine".
    pub unsafe fn read_object_internal(&self) -> MaybeDirectHandle<Object> {
        let mut tag: SerializationTag = 0;
        if !self.read_tag().to(tag.p()) {
            return MaybeDirectHandle::new();
        }
        let on = tag;
        match on {
            serialization_tag::VERIFY_OBJECT_COUNT => {
                // Read the count and ignore it.
                if self.read_varint_u32().is_nothing() {
                    return MaybeDirectHandle::new();
                }
                self.read_object()
            }
            serialization_tag::UNDEFINED => {
                MaybeDirectHandle::<Object>::from_handle::<Undefined, _>(self.isolate.factory().undefined_value())
            }
            serialization_tag::NULL => {
                MaybeDirectHandle::<Object>::from_handle::<Null, _>(self.isolate.factory().null_value())
            }
            serialization_tag::TRUE => {
                MaybeDirectHandle::<Object>::from_handle::<True, _>(self.isolate.factory().true_value())
            }
            serialization_tag::FALSE => {
                MaybeDirectHandle::<Object>::from_handle::<False, _>(self.isolate.factory().false_value())
            }
            serialization_tag::INT32 => {
                let number = self.read_zig_zag();
                if number.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_handle_number(
                    self.isolate.factory().new_number_from_int(number.from_just()),
                )
            }
            serialization_tag::UINT32 => {
                let number = self.read_varint_u32();
                if number.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_handle_number(
                    self.isolate.factory().new_number_from_uint_young(number.from_just()),
                )
            }
            serialization_tag::DOUBLE => {
                let number = self.read_double();
                if number.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_handle_number(
                    self.isolate.factory().new_number_young(number.from_just()),
                )
            }
            serialization_tag::BIGINT => MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_bigint()),
            serialization_tag::UTF8_STRING => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_utf8_string(AllocationType::Young))
            }
            serialization_tag::ONE_BYTE_STRING => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_one_byte_string(AllocationType::Young))
            }
            serialization_tag::TWO_BYTE_STRING => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_two_byte_string(AllocationType::Young))
            }
            serialization_tag::OBJECT_REFERENCE => {
                let mut id: u32 = 0;
                if !self.read_varint_u32().to(id.p()) {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.get_object_with_id(id))
            }
            serialization_tag::BEGIN_JS_OBJECT => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_object())
            }
            serialization_tag::BEGIN_SPARSE_JS_ARRAY => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_sparse_js_array())
            }
            serialization_tag::BEGIN_DENSE_JS_ARRAY => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_dense_js_array())
            }
            serialization_tag::DATE => MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_date()),
            serialization_tag::TRUE_OBJECT
            | serialization_tag::FALSE_OBJECT
            | serialization_tag::NUMBER_OBJECT
            | serialization_tag::BIGINT_OBJECT
            | serialization_tag::STRING_OBJECT => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_primitive_wrapper(tag))
            }
            serialization_tag::REGEXP => MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_regexp()),
            serialization_tag::BEGIN_JS_MAP => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_map())
            }
            serialization_tag::BEGIN_JS_SET => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_set())
            }
            serialization_tag::ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_array_buffer(
                    SharedFlag::new(false),
                    ResizableFlag::new(false),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::RESIZABLE_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_array_buffer(
                    SharedFlag::new(false),
                    ResizableFlag::new(true),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::IMMUTABLE_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_array_buffer(
                    SharedFlag::new(false),
                    ResizableFlag::new(false),
                    /* is_immutable */ true,
                ))
            }
            serialization_tag::SHARED_IMMUTABLE_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_shared_immutable_js_array_buffer())
            }
            serialization_tag::ARRAY_BUFFER_TRANSFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_transferred_js_array_buffer())
            }
            serialization_tag::SHARED_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_js_array_buffer(
                    SharedFlag::new(true),
                    ResizableFlag::new(false),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::ERROR => self.read_js_error(),
            serialization_tag::WASM_MODULE_TRANSFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_wasm_module_transfer())
            }
            serialization_tag::WASM_MEMORY_TRANSFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_wasm_memory())
            }
            serialization_tag::HOST_OBJECT => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(self.read_host_object())
            }
            _ => {
                if on == serialization_tag::SHARED_OBJECT {
                    if self.version >= 15 {
                        return MaybeDirectHandle::from_maybe_direct_handle(self.read_shared_object());
                    }
                }
                // Before there was an explicit tag for host objects, all unknown tags
                // were delegated to the host.
                if self.version < 13 {
                    self.m().position = self.position.sub(1);
                    return MaybeDirectHandle::from_maybe_direct_handle(self.read_host_object());
                }
                MaybeDirectHandle::<Object>::new()
            }
        }
    }

    /// Reads a string intended to be part of a more complicated object.
    /// Before v12, these are UTF-8 strings. After, they can be any encoding
    /// permissible for a string (with the relevant tag).
    pub unsafe fn read_string(&self) -> MaybeDirectHandle<String> {
        if self.version < 12 {
            return self.read_utf8_string(AllocationType::Young);
        }
        let mut object = DirectHandle::<Object, Handle<Object>>::new();
        if !self.read_object().to_handle_direct_handle_ptr(object.p()) || !heap_object::is_string(object.deref_object())
        {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<String, Object, _, DirectHandle<String>>(object))
    }

    /// Reading V8 objects of specific kinds.
    /// The tag is assumed to have already been read.
    pub unsafe fn read_bigint(&self) -> MaybeDirectHandle<BigInt> {
        let mut bitfield: u32 = 0;
        if !self.read_varint_u32().to(bitfield.p()) {
            return MaybeDirectHandle::new();
        }
        let bytelength = BigInt::digits_byte_length_for_bitfield(bitfield);
        let mut digits_storage = Vector::<u8>::new();
        if !self.read_raw_bytes(bytelength).to_ptr(digits_storage.p()) {
            return MaybeDirectHandle::new();
        }
        BigInt::from_serialized_digits(self.isolate, bitfield, digits_storage)
    }

    pub unsafe fn read_utf8_string(&self, allocation: AllocationType) -> MaybeDirectHandle<String> {
        let mut utf8_length: u32 = 0;
        if !self.read_varint_u32().to(utf8_length.p()) {
            return MaybeDirectHandle::new();
        }
        // utf8_length is checked in read_raw_bytes.
        let mut utf8_bytes = Vector::<u8>::new();
        if !self.read_raw_bytes(utf8_length as usize).to_ptr(utf8_bytes.p()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_maybe_handle(self.isolate.factory().new_string_from_utf8_u8(
            utf8_bytes,
            Utf8Variant::LossyUtf8,
            allocation,
        ))
    }

    pub unsafe fn read_one_byte_string(&self, allocation: AllocationType) -> MaybeDirectHandle<String> {
        let mut byte_length: u32 = 0;
        let mut bytes = Vector::<u8>::new();
        if !self.read_varint_u32().to(byte_length.p()) {
            return MaybeDirectHandle::new();
        }
        // byte_length is checked in read_raw_bytes.
        if !self.read_raw_bytes(byte_length as usize).to_ptr(bytes.p()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_maybe_handle(self.isolate.factory().new_string_from_one_byte(bytes, allocation))
    }

    pub unsafe fn read_two_byte_string(&self, allocation: AllocationType) -> MaybeDirectHandle<String> {
        let mut byte_length: u32 = 0;
        let mut bytes = Vector::<u8>::new();
        if !self.read_varint_u32().to(byte_length.p()) {
            return MaybeDirectHandle::new();
        }
        // byte_length is checked in read_raw_bytes.
        if byte_length as usize % size_of::<u16>() != 0 || !self.read_raw_bytes(byte_length as usize).to_ptr(bytes.p())
        {
            return MaybeDirectHandle::new();
        }
        // Allocate an uninitialized string so that we can do a raw memcpy into the
        // string on the heap (regardless of alignment).
        if byte_length == 0 {
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(self.isolate.factory().empty_string());
        }
        let mut string = <DirectHandle<SeqTwoByteString>>::new();
        if !self
            .isolate
            .factory()
            .new_raw_two_byte_string(
                (byte_length as usize / size_of::<u16>()) as u32,
                allocation,
                AllocationHint::new(),
            )
            .to_handle_direct_handle(string.p())
        {
            return MaybeDirectHandle::new();
        }
        // Copy the bytes directly into the new string.
        // Warning: this uses host endianness.
        let no_gc = DisallowGarbageCollection::new();
        rt::memcpy(string.get_chars(no_gc).cast::<rt::c_void>(), bytes.begin().cast::<rt::c_void>(), bytes.size());
        MaybeDirectHandle::from_direct_handle_seq_two_byte_string(string)
    }

    pub unsafe fn read_js_object(&self) -> MaybeDirectHandle<JSObject> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, MaybeDirectHandle::<JSObject>::new());
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let object = <DirectHandle<JSObject>>::from_handle(self.isolate.factory().new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_object(object));
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        if !self.read_js_object_properties(object, serialization_tag::END_JS_OBJECT, true).to(num_properties.p())
            || !self.read_varint_u32().to(expected_num_properties.p())
            || num_properties != expected_num_properties
        {
            return MaybeDirectHandle::new();
        }
        rt::dcheck!(self.has_object_with_id(id));
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_direct_handle::<_, _, Tagged<JSObject>>(object))
    }

    pub unsafe fn read_sparse_js_array(&self) -> MaybeDirectHandle<JSArray> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, MaybeDirectHandle::<JSArray>::new());
        let mut length: u32 = 0;
        if !self.read_varint_u32().to(length.p()) {
            return MaybeDirectHandle::new();
        }
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let array = <DirectHandle<JSArray>>::from_handle(self.isolate.factory().new_js_array(
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        maybe_return!(JSArray::set_length_isolate(self.isolate, array, length), MaybeDirectHandle::<JSArray>::new());
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array(array));
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        let mut expected_length: u32 = 0;
        if !self
            .read_js_object_properties(
                DirectHandle::from_direct_handle_js_array(array),
                serialization_tag::END_SPARSE_JS_ARRAY,
                false,
            )
            .to(num_properties.p())
            || !self.read_varint_u32().to(expected_num_properties.p())
            || !self.read_varint_u32().to(expected_length.p())
            || num_properties != expected_num_properties
            || length != expected_length
        {
            return MaybeDirectHandle::new();
        }
        rt::dcheck!(self.has_object_with_id(id));
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_direct_handle::<_, _, Tagged<JSArray>>(array))
    }

    pub unsafe fn read_dense_js_array(&self) -> MaybeDirectHandle<JSArray> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, MaybeDirectHandle::<JSArray>::new());
        // We shouldn't permit an array larger than the biggest we can request from
        // V8. As an additional sanity check, since each entry will take at least one
        // byte to encode, if there are fewer bytes than that we can also fail fast.
        let mut length: u32 = 0;
        if !self.read_varint_u32().to(length.p())
            || length > FixedArray::MAX_LENGTH
            || length as usize > rt::ptr_diff(self.end, self.position) as usize
        {
            return MaybeDirectHandle::new();
        }
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let array = <DirectHandle<JSArray>>::from_handle(self.isolate.factory().new_js_array_elements_kind(
            ElementsKind::HOLEY_ELEMENTS,
            length,
            length,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            AllocationType::Young,
        ));
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array(array));
        let elements = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()),
            self.isolate,
        );
        let elements_length = *Ptr::to(&mut elements.ulength()).value_move();
        let mut i: u32 = 0;
        while i < length {
            'next: {
                let mut tag: SerializationTag = 0;
                if self.peek_tag().to(tag.p()) && tag == serialization_tag::THE_HOLE {
                    self.consume_tag(serialization_tag::THE_HOLE);
                    break 'next;
                }
                let mut element = DirectHandle::<Object, Handle<Object>>::new();
                if !self.read_object().to_handle_direct_handle_ptr(element.p()) {
                    return MaybeDirectHandle::new();
                }
                // Serialization versions less than 11 encode the hole the same as
                // undefined. For consistency with previous behavior, store these as the
                // hole. Past version 11, undefined means undefined.
                if self.version < 11 && is_undefined_object(element.deref_object()) {
                    break 'next;
                }
                // Safety check.
                if i >= elements_length {
                    return MaybeDirectHandle::new();
                }
                elements.set_value(i, element.deref_object(), DEFAULT_MODE);
            }
            i += 1;
        }
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        let mut expected_length: u32 = 0;
        if !self
            .read_js_object_properties(
                DirectHandle::from_direct_handle_js_array(array),
                serialization_tag::END_DENSE_JS_ARRAY,
                false,
            )
            .to(num_properties.p())
            || !self.read_varint_u32().to(expected_num_properties.p())
            || !self.read_varint_u32().to(expected_length.p())
            || num_properties != expected_num_properties
            || length != expected_length
        {
            return MaybeDirectHandle::new();
        }
        rt::dcheck!(self.has_object_with_id(id));
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_direct_handle::<_, _, Tagged<JSArray>>(array))
    }

    pub unsafe fn read_js_date(&self) -> MaybeDirectHandle<JSDate> {
        let mut value = 0.0f64;
        if !self.read_double().to(value.p()) {
            return MaybeDirectHandle::new();
        }
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut date = <DirectHandle<JSDate>>::new();
        if !JSDate::make(
            self.isolate,
            DirectHandle::from_handle(self.isolate.date_function()),
            DirectHandle::from_handle_js_function(self.isolate.date_function()),
            value,
        )
        .to_handle(date.p())
        {
            return MaybeDirectHandle::new();
        }
        self.add_object_with_id(id, <DirectHandle<JSReceiver>>::from_direct_handle_js_date(date));
        MaybeDirectHandle::from_direct_handle(date)
    }

    pub unsafe fn read_js_primitive_wrapper(&self, tag: SerializationTag) -> MaybeDirectHandle<JSPrimitiveWrapper> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let value: DirectHandle<JSPrimitiveWrapper>;
        match tag {
            serialization_tag::TRUE_OBJECT => {
                value = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
                    JSPrimitiveWrapper,
                    JSObject,
                    _,
                    Handle_2<JSPrimitiveWrapper>,
                >(
                    self.isolate.factory().new_js_object(
                        DirectHandle::from_handle(self.isolate.boolean_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ),
                ));
                value.arrow().arrow().arrow().set_value(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).true_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::FALSE_OBJECT => {
                value = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
                    JSPrimitiveWrapper,
                    JSObject,
                    _,
                    Handle_2<JSPrimitiveWrapper>,
                >(
                    self.isolate.factory().new_js_object(
                        DirectHandle::from_handle(self.isolate.boolean_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ),
                ));
                value.arrow().arrow().arrow().set_value(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).false_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::NUMBER_OBJECT => {
                let mut number = 0.0f64;
                if !self.read_double().to(number.p()) {
                    return MaybeDirectHandle::new();
                }
                value = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
                    JSPrimitiveWrapper,
                    JSObject,
                    _,
                    Handle_2<JSPrimitiveWrapper>,
                >(
                    self.isolate.factory().new_js_object(
                        DirectHandle::from_handle(self.isolate.number_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ),
                ));
                let number_object = DirectHandle::<Number, Handle<Number>>::from_handle(
                    self.isolate.factory().new_number_young(number),
                );
                value.arrow().arrow().arrow().set_value(
                    TaggedUnion::from_tagged_union_3(number_object.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::BIGINT_OBJECT => {
                let mut bigint = <DirectHandle<BigInt>>::new();
                if !self.read_bigint().to_handle(bigint.p()) {
                    return MaybeDirectHandle::new();
                }
                value = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
                    JSPrimitiveWrapper,
                    JSObject,
                    _,
                    Handle_2<JSPrimitiveWrapper>,
                >(
                    self.isolate.factory().new_js_object(
                        DirectHandle::from_handle(self.isolate.bigint_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ),
                ));
                value
                    .arrow()
                    .arrow()
                    .arrow()
                    .set_value(TaggedUnion::from_tagged(bigint.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            serialization_tag::STRING_OBJECT => {
                let mut string = <DirectHandle<String>>::new();
                if !self.read_string().to_handle(string.p()) {
                    return MaybeDirectHandle::new();
                }
                value = <DirectHandle<JSPrimitiveWrapper>>::from_handle(cast::<
                    JSPrimitiveWrapper,
                    JSObject,
                    _,
                    Handle_2<JSPrimitiveWrapper>,
                >(
                    self.isolate.factory().new_js_object(
                        DirectHandle::from_handle(self.isolate.string_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ),
                ));
                value
                    .arrow()
                    .arrow()
                    .arrow()
                    .set_value(TaggedUnion::from_tagged(string.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            _ => {
                unreachable!();
            }
        }
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_primitive_wrapper(value));
        MaybeDirectHandle::from_direct_handle(value)
    }

    pub unsafe fn read_js_regexp(&self) -> MaybeDirectHandle<JSRegExp> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut pattern = <DirectHandle<String>>::new();
        let mut raw_flags: u32 = 0;
        let mut regexp = <DirectHandle<JSRegExp>>::new();
        if !self.read_string().to_handle(pattern.p()) || !self.read_varint_u32().to(raw_flags.p()) {
            return MaybeDirectHandle::new();
        }
        // Ensure the deserialized flags are valid.
        let mut bad_flags_mask: u32 = u32::MAX << JSRegExp::FLAG_COUNT;
        // Linear is accepted only with the appropriate flag.
        if !V8_FLAGS.enable_experimental_regexp_engine.to_value() {
            bad_flags_mask |= JSRegExpFlag::Linear as u32;
        }
        if (raw_flags & bad_flags_mask) != 0
            || !RegExp::verify_flags(Flags::with_mask(raw_flags as i32))
            || !JSRegExp::make(self.isolate, pattern, Flags::with_mask(raw_flags), JSRegExp::NO_BACKTRACK_LIMIT)
                .to_handle(regexp.p())
        {
            return MaybeDirectHandle::new();
        }
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_regexp(regexp));
        MaybeDirectHandle::from_direct_handle(regexp)
    }
}

pub unsafe fn canonicalize_collection_key(
    isolate: Ptr<Isolate>,
    key: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<Object, Handle<Object>> {
    if heap_object::is_string(key.deref_object()) {
        // Deserialized strings are allocated as fresh SeqStrings, whereas
        // OrderedHashTable CSA lookups require string keys to be internalized
        // (compared by pointer equality).
        return DirectHandle::from_direct_handle(isolate.factory().internalize_string_direct_handle_string(cast::<
            String,
            Object,
            _,
            _,
        >(
            key
        )));
    }
    check!(
        !is_heap_number(key.deref_object())
            || cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(key.deref_object()).value() != 0.0,
        c"!IsHeapNumber(*key) || Cast<HeapNumber>(*key)->value() != 0.0"
    );
    key
}

impl ValueDeserializer {
    pub unsafe fn read_js_map(&self) -> MaybeDirectHandle<JSMap> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, MaybeDirectHandle::<JSMap>::new());
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let map = self.isolate.factory().new_js_map();
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_map(map));
        // We can populate the table directly because:
        // 1) The resulting object is not observable until deserialization is over, so
        //    we do not need to deal with live iterators.
        // 2) We are populating the table from a serialized source JSMap table, so the
        //    keys are already valid/canonicalized (once strings are internalized) and
        //    do not contain duplicates.
        let mut length: u32 = 0;
        loop {
            let mut tag: SerializationTag = 0;
            if !self.peek_tag().to(tag.p()) {
                return MaybeDirectHandle::new();
            }
            if tag == serialization_tag::END_JS_MAP {
                self.consume_tag(serialization_tag::END_JS_MAP);
                break;
            }
            let _loop_scope = rt::scoped(HandleScope::new(self.isolate));
            let mut key = DirectHandle::<Object, Handle<Object>>::new();
            let mut value = DirectHandle::<Object, Handle<Object>>::new();
            if !self.read_object().to_handle_direct_handle_ptr(key.p())
                || !self.read_object().to_handle_direct_handle_ptr(value.p())
            {
                return MaybeDirectHandle::new();
            }
            key = canonicalize_collection_key(self.isolate, key);
            let mut table = Handle_2::with_object(
                cast::<OrderedHashMap, Object, _, Tagged<OrderedHashMap>>(map.table()),
                self.isolate,
            );
            if !OrderedHashMap::add(self.isolate, table, key, value).to_handle(table.p()) {
                return MaybeDirectHandle::new();
            }
            map.set_table(
                TaggedObject::from_tagged_impl(table.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            length = length.wrapping_add(2);
        }
        let mut expected_length: u32 = 0;
        if !self.read_varint_u32().to(expected_length.p()) || length != expected_length {
            return MaybeDirectHandle::new();
        }
        rt::dcheck!(self.has_object_with_id(id));
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_direct_handle::<_, _, Tagged<JSMap>>(map))
    }

    pub unsafe fn read_js_set(&self) -> MaybeDirectHandle<JSSet> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!(self.isolate, MaybeDirectHandle::<JSSet>::new());
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let set = self.isolate.factory().new_js_set();
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_set(set));
        // We can populate the table directly because:
        // 1) The resulting object is not observable until deserialization is over, so
        //    we do not need to deal with live iterators.
        // 2) We are populating the table from a serialized source JSSet table, so the
        //    keys are already valid/canonicalized (once strings are internalized) and
        //    do not contain duplicates.
        let mut length: u32 = 0;
        loop {
            let mut tag: SerializationTag = 0;
            if !self.peek_tag().to(tag.p()) {
                return MaybeDirectHandle::new();
            }
            if tag == serialization_tag::END_JS_SET {
                self.consume_tag(serialization_tag::END_JS_SET);
                break;
            }
            let _loop_scope = rt::scoped(HandleScope::new(self.isolate));
            let mut key = DirectHandle::<Object, Handle<Object>>::new();
            if !self.read_object().to_handle_direct_handle_ptr(key.p()) {
                return MaybeDirectHandle::new();
            }
            key = canonicalize_collection_key(self.isolate, key);
            let mut table = <DirectHandle<OrderedHashSet>>::with_object(
                cast::<OrderedHashSet, Object, _, Tagged<OrderedHashSet>>(set.table()),
                self.isolate,
            );
            if !OrderedHashSet::add_direct_handle(self.isolate, table, key).to_handle(table.p()) {
                return MaybeDirectHandle::new();
            }
            set.set_table(
                TaggedObject::from_tagged_impl(table.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            length = length.wrapping_add(1);
        }
        let mut expected_length: u32 = 0;
        if !self.read_varint_u32().to(expected_length.p()) || length != expected_length {
            return MaybeDirectHandle::new();
        }
        rt::dcheck!(self.has_object_with_id(id));
        MaybeDirectHandle::from_direct_handle(scope.close_and_escape_direct_handle::<_, _, Tagged<JSSet>>(set))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_js_array_buffer(
        &self,
        is_shared: SharedFlag,
        is_resizable: ResizableFlag,
        is_immutable: bool,
    ) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        if *is_shared.to_ref() {
            let mut clone_id: u32 = 0;
            let mut sab_value = Local::<SharedArrayBuffer>::new();
            if !self.read_varint_u32().to(clone_id.p())
                || self.delegate.is_null()
                || !self
                    .delegate
                    .dyn_get_shared_array_buffer_from_id(self.isolate.cast(), clone_id)
                    .to_local(sab_value.p())
            {
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            let mut array_buffer = Utils::open_direct_handle_shared_array_buffer(sab_value.deref());
            // DCHECK_EQ(is_shared, array_buffer->is_shared());
            self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
            rt::scoped!(shared_ptr<BackingStore>, backing_store = array_buffer.get_backing_store());
            if backing_store.to_bool() && backing_store.is_wasm_memory() {
                JSReceiver::set_integrity_level(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                    FROZEN,
                    ShouldThrow::DontThrow,
                )
                .check();
                let mut resizable_subtag: u8 = 0;
                if !self.read_varint_u8().to(resizable_subtag.p()) {
                    return MaybeDirectHandle::new();
                }
                if resizable_subtag == wasm_memory_array_buffer_tag::RESIZABLE {
                    array_buffer.set_is_resizable_by_js(ResizableFlag::new(true));
                    // GSABs don't use byte_length getter; avoid DCHECK from firing.
                    array_buffer.set_byte_length(0);
                    let mut wasm_memory_obj = DirectHandle::<Object, Handle<Object>>::new();
                    if !self.read_object().to_handle_direct_handle_ptr(wasm_memory_obj.p()) {
                        return MaybeDirectHandle::new();
                    }
                    if !is_wasm_memory_object(wasm_memory_obj.deref_object()) {
                        return MaybeDirectHandle::new();
                    }
                    // If this ArrayBuffer is the WasmMemoryObject's primary buffer,
                    // WasmMemoryObject::set_new_buffer will also fix it up and set the link.
                    // If it is not the primary buffer (e.g. displaced by
                    // toFixedLengthBuffer()), we must fix up max_byte_length and establish
                    // the link to the WasmMemoryObject here.
                    cast::<WasmMemoryObject, Object, _, Tagged<WasmMemoryObject>>(wasm_memory_obj.deref_object())
                        .fix_up_resizable_array_buffer(array_buffer.deref());
                    Object::set_property_isolate(
                        self.isolate,
                        DirectHandle::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::from_handle_symbol(self.isolate.factory().array_buffer_wasm_memory_symbol()),
                        wasm_memory_obj,
                        StoreOrigin::MaybeKeyed,
                        nothing::<ShouldThrow>(),
                    )
                    .check();
                } else if resizable_subtag == wasm_memory_array_buffer_tag::FIXED_LENGTH {
                    // DCHECK(!array_buffer->is_resizable_by_js());
                    let mut byte_length: usize = 0;
                    if !self.read_varint_usize().to(byte_length.p()) {
                        return MaybeDirectHandle::new();
                    }
                    if byte_length > array_buffer.byte_length() {
                        return MaybeDirectHandle::new();
                    }
                    array_buffer.set_byte_length(byte_length);
                    array_buffer.set_max_byte_length(byte_length);
                } else {
                    return MaybeDirectHandle::new();
                }
            }
            return MaybeDirectHandle::from_direct_handle(array_buffer);
        }
        let mut byte_length: usize = 0;
        if !self.read_size_t(byte_length.p()) {
            return MaybeDirectHandle::new();
        }
        let mut max_byte_length = byte_length;
        if *is_resizable.to_ref() {
            if !self.read_size_t(max_byte_length.p()) {
                return MaybeDirectHandle::new();
            }
            if byte_length > max_byte_length {
                return MaybeDirectHandle::new();
            }
        }
        if byte_length > rt::ptr_diff(self.end, self.position) as usize {
            return MaybeDirectHandle::new();
        }
        let result =
            MaybeDirectHandle::from_maybe_handle(self.isolate.factory().new_js_array_buffer_and_backing_store_usize(
                byte_length,
                max_byte_length,
                InitializedFlag::new(false),
                if *is_resizable.to_ref() { ResizableFlag::new(true) } else { ResizableFlag::new(false) },
                AllocationType::Young,
            ));
        let mut array_buffer = <DirectHandle<JSArrayBuffer>>::new();
        if !result.to_handle(array_buffer.p()) {
            return result;
        }
        if is_immutable {
            array_buffer.make_immutable(self.isolate);
        }
        if byte_length > 0 {
            rt::memcpy(array_buffer.backing_store(), self.position.cast::<rt::c_void>(), byte_length);
        }
        self.m().position = self.position.add(byte_length);
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }

    pub unsafe fn read_transferred_js_array_buffer(&self) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut transfer_id: u32 = 0;
        let mut transfer_map = <DirectHandle<SimpleNumberDictionary>>::new();
        if !self.read_varint_u32().to(transfer_id.p())
            || !self.array_buffer_transfer_map.to_handle_direct_handle(transfer_map.p())
        {
            return MaybeDirectHandle::new();
        }
        let index = transfer_map.find_entry::<Isolate, u32, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK }, NumberDictionaryBaseShape, NumberDictionaryBaseShape>(self.isolate, transfer_id);
        if index.is_not_found() {
            return MaybeDirectHandle::new();
        }
        let array_buffer = <DirectHandle<JSArrayBuffer>>::with_object(
            cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(transfer_map.value_at(index)),
            self.isolate,
        );
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }

    pub unsafe fn read_shared_immutable_js_array_buffer(&self) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut backing_store_id: u32 = 0;
        if !self.read_varint_u32().to(backing_store_id.p()) {
            return MaybeDirectHandle::new();
        }
        if backing_store_id as usize >= self.shared_immutable_backing_stores.size() {
            return MaybeDirectHandle::new();
        }
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store =
                shared_ptr::new_copy(*self.shared_immutable_backing_stores.index_mut(backing_store_id as usize))
        );
        if !backing_store.to_bool() {
            return MaybeDirectHandle::new();
        }
        check!(!*backing_store.is_resizable_by_js().to_ref(), c"!backing_store->is_resizable_by_js()");
        let array_buffer = <DirectHandle<JSArrayBuffer>>::from_handle(
            self.isolate.factory().new_js_array_buffer(shared_ptr::new_move(backing_store.p()), AllocationType::Young),
        );
        array_buffer.make_immutable(self.isolate);
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_array_buffer(array_buffer));
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }

    pub unsafe fn read_js_array_buffer_view(
        &self,
        buffer: DirectHandle<JSArrayBuffer>,
    ) -> MaybeDirectHandle<JSArrayBufferView> {
        let buffer_byte_length = buffer.get_byte_length();
        let mut tag: u8 = 0;
        let mut byte_offset: usize = 0;
        let mut byte_length: usize = 0;
        let mut flags: u32 = 0;
        if !self.read_varint_u8().to(tag.p())
            || !self.read_size_t(byte_offset.p())
            || !self.read_size_t(byte_length.p())
            || byte_offset > buffer_byte_length
            || byte_length > buffer_byte_length.wrapping_sub(byte_offset)
        {
            return MaybeDirectHandle::new();
        }
        let should_read_flags = self.version >= 14 || self.version_13_broken_data_mode;
        if should_read_flags && !self.read_varint_u32().to(flags.p()) {
            return MaybeDirectHandle::new();
        }
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut external_array_type = EXTERNAL_INT8_ARRAY;
        let mut element_size: u32 = 0;
        match tag {
            array_buffer_view_tag::DATA_VIEW => {
                let mut is_length_tracking = false;
                let mut is_backed_by_rab = false;
                if !self.validate_js_array_buffer_view_flags(
                    buffer.deref(),
                    flags,
                    is_length_tracking.p(),
                    is_backed_by_rab.p(),
                ) {
                    return MaybeDirectHandle::new();
                }
                let data_view = <DirectHandle<JSDataViewOrRabGsabDataView>>::from_handle(
                    self.isolate.factory().new_js_data_view_or_rab_gsab_data_view(
                        buffer,
                        byte_offset,
                        byte_length,
                        is_length_tracking,
                    ),
                );
                check_eq!(
                    is_backed_by_rab,
                    data_view.is_backed_by_rab(),
                    c"is_backed_by_rab == data_view->is_backed_by_rab()"
                );
                check_eq!(
                    is_length_tracking,
                    data_view.is_length_tracking(),
                    c"is_length_tracking == data_view->is_length_tracking()"
                );
                self.add_object_with_id(
                    id,
                    <DirectHandle<JSReceiver>>::from_direct_handle_js_data_view_or_rab_gsab_data_view(data_view),
                );
                return MaybeDirectHandle::<JSArrayBufferView>::from_direct_handle_js_data_view_or_rab_gsab_data_view(
                    data_view,
                );
            }
            array_buffer_view_tag::UINT8_ARRAY => {
                external_array_type = EXTERNAL_UINT8_ARRAY;
                element_size = size_of::<u8>() as u32;
            }
            array_buffer_view_tag::INT8_ARRAY => {
                external_array_type = EXTERNAL_INT8_ARRAY;
                element_size = size_of::<i8>() as u32;
            }
            array_buffer_view_tag::UINT16_ARRAY => {
                external_array_type = EXTERNAL_UINT16_ARRAY;
                element_size = size_of::<u16>() as u32;
            }
            array_buffer_view_tag::INT16_ARRAY => {
                external_array_type = EXTERNAL_INT16_ARRAY;
                element_size = size_of::<i16>() as u32;
            }
            array_buffer_view_tag::UINT32_ARRAY => {
                external_array_type = EXTERNAL_UINT32_ARRAY;
                element_size = size_of::<u32>() as u32;
            }
            array_buffer_view_tag::INT32_ARRAY => {
                external_array_type = EXTERNAL_INT32_ARRAY;
                element_size = size_of::<i32>() as u32;
            }
            array_buffer_view_tag::BIG_UINT64_ARRAY => {
                external_array_type = EXTERNAL_BIG_UINT64_ARRAY;
                element_size = size_of::<usize>() as u32;
            }
            array_buffer_view_tag::BIGINT64_ARRAY => {
                external_array_type = EXTERNAL_BIGINT64_ARRAY;
                element_size = size_of::<isize>() as u32;
            }
            array_buffer_view_tag::UINT8_CLAMPED_ARRAY => {
                external_array_type = EXTERNAL_UINT8_CLAMPED_ARRAY;
                element_size = size_of::<u8>() as u32;
            }
            array_buffer_view_tag::FLOAT32_ARRAY => {
                external_array_type = EXTERNAL_FLOAT32_ARRAY;
                element_size = size_of::<f32>() as u32;
            }
            array_buffer_view_tag::FLOAT64_ARRAY => {
                external_array_type = EXTERNAL_FLOAT64_ARRAY;
                element_size = size_of::<f64>() as u32;
            }
            array_buffer_view_tag::FLOAT16_ARRAY => {
                external_array_type = EXTERNAL_FLOAT16_ARRAY;
                element_size = size_of::<u16>() as u32;
            }
            _ => {}
        }
        if element_size == 0 || byte_offset % element_size as usize != 0 || byte_length % element_size as usize != 0 {
            return MaybeDirectHandle::new();
        }
        let mut is_length_tracking = false;
        let mut is_backed_by_rab = false;
        if !self.validate_js_array_buffer_view_flags(
            buffer.deref(),
            flags,
            is_length_tracking.p(),
            is_backed_by_rab.p(),
        ) {
            return MaybeDirectHandle::new();
        }
        let typed_array = <DirectHandle<JSTypedArray>>::from_handle(self.isolate.factory().new_js_typed_array(
            external_array_type,
            buffer,
            byte_offset,
            byte_length / element_size as usize,
            is_length_tracking,
        ));
        check_eq!(
            is_length_tracking,
            typed_array.is_length_tracking(),
            c"is_length_tracking == typed_array->is_length_tracking()"
        );
        check_eq!(
            is_backed_by_rab,
            typed_array.is_backed_by_rab(),
            c"is_backed_by_rab == typed_array->is_backed_by_rab()"
        );
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_typed_array(typed_array));
        MaybeDirectHandle::from_direct_handle_js_typed_array(typed_array)
    }

    pub unsafe fn validate_js_array_buffer_view_flags(
        &self,
        buffer: Tagged<JSArrayBuffer>,
        serialized_flags: u32,
        is_length_tracking: Ptr<bool>,
        is_backed_by_rab: Ptr<bool>,
    ) -> bool {
        *is_length_tracking.m() =
            <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(serialized_flags);
        *is_backed_by_rab.m() =
            <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(serialized_flags);
        // TODO(marja): When the version number is bumped the next time, check that
        // serialized_flags doesn't contain spurious 1-bits.

        if *is_backed_by_rab || *is_length_tracking {
            if !*buffer.is_resizable_by_js().to_ref() {
                return false;
            }
            if *is_backed_by_rab && *buffer.is_shared().to_ref() {
                return false;
            }
        }
        // The RAB-ness of the buffer and the TA's "is_backed_by_rab" need to be in
        // sync.
        if *buffer.is_resizable_by_js().to_ref() && !*buffer.is_shared().to_ref() && !*is_backed_by_rab {
            return false;
        }
        true
    }

    pub unsafe fn read_js_error(&self) -> MaybeDirectHandle<Object> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut tag: u8 = 0;
        read_next_error_tag!(self, tag);
        // Read error type constructor.
        let constructor: DirectHandle<JSFunction>;
        match tag {
            error_tag::EVAL_ERROR_PROTOTYPE => {
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.eval_error_function());
                read_next_error_tag!(self, tag);
            }
            error_tag::RANGE_ERROR_PROTOTYPE => {
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.range_error_function());
                read_next_error_tag!(self, tag);
            }
            error_tag::REFERENCE_ERROR_PROTOTYPE => {
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.reference_error_function());
                read_next_error_tag!(self, tag);
            }
            error_tag::SYNTAX_ERROR_PROTOTYPE => {
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.syntax_error_function());
                read_next_error_tag!(self, tag);
            }
            error_tag::TYPE_ERROR_PROTOTYPE => {
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.type_error_function());
                read_next_error_tag!(self, tag);
            }
            error_tag::URI_ERROR_PROTOTYPE => {
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.uri_error_function());
                read_next_error_tag!(self, tag);
            }
            _ => {
                // The default prototype in the deserialization side is Error.prototype,
                // so we don't have to do anything here.
                constructor = <DirectHandle<JSFunction>>::from_handle(self.isolate.error_function());
            }
        }
        // Check for message property.
        let mut message =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.isolate.factory().undefined_value());
        if tag == error_tag::MESSAGE {
            let mut message_string = <DirectHandle<String>>::new();
            if !self.read_string().to_handle(message_string.p()) {
                return MaybeDirectHandle::from_maybe_direct_handle(MaybeDirectHandle::<JSObject>::new());
            }
            message = DirectHandle::<Object, Handle<Object>>::from_direct_handle(message_string);
            read_next_error_tag!(self, tag);
        }
        // Check for stack property.
        let mut stack =
            DirectHandleUndefinedUnionString::from_handle_undefined(self.isolate.factory().undefined_value());
        if tag == error_tag::STACK {
            let mut stack_string = <DirectHandle<String>>::new();
            if !self.read_string().to_handle(stack_string.p()) {
                return MaybeDirectHandle::from_maybe_direct_handle(MaybeDirectHandle::<JSObject>::new());
            }
            stack = DirectHandleUndefinedUnionString::from_direct_handle(stack_string);
            read_next_error_tag!(self, tag);
        }
        // Create error object before adding the cause property.
        let mut error = <DirectHandle<JSObject>>::new();
        let no_caller = DirectHandle::<Object, Handle<Object>>::new();
        let undefined_options =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.isolate.factory().undefined_value());
        if !ErrorUtils::construct_with_mode(
            self.isolate,
            constructor,
            DirectHandle::from_direct_handle_js_function(constructor),
            message,
            undefined_options,
            FrameSkipMode::SKIP_NONE,
            no_caller,
            StackTraceCollection::Disabled,
        )
        .to_handle_direct_handle(error.p())
        {
            return MaybeDirectHandle::new();
        }
        ErrorUtils::set_formatted_stack(
            self.isolate,
            error,
            DirectHandle::<JSAny, Handle<JSAny>>::from_direct_handle_undefined_union(stack),
        );
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_object(error));
        // Add cause property if needed.
        if tag == error_tag::CAUSE {
            let mut cause = DirectHandle::<Object, Handle<Object>>::new();
            if !self.read_object().to_handle_direct_handle_ptr(cause.p()) {
                return MaybeDirectHandle::from_maybe_direct_handle(MaybeDirectHandle::<JSObject>::new());
            }
            let cause_string =
                <DirectHandle<Name>>::from_handle_internalized_string(self.isolate.factory().cause_string());
            if JSObject::set_own_property_ignore_attributes(error, cause_string, cause, DONT_ENUM).is_null() {
                return MaybeDirectHandle::from_maybe_direct_handle(MaybeDirectHandle::<JSObject>::new());
            }
            read_next_error_tag!(self, tag);
        }
        if tag != error_tag::END {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle_js_object(error)
    }
}

macro_rules! read_next_error_tag {
    ($this:expr, $tag:expr) => {
        if !$this.read_varint_u8().to($tag.p()) {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_maybe_direct_handle(
                crate::src::handles::maybe_handles::MaybeDirectHandle::<crate::src::objects::js_objects::JSObject>::new(
                ),
            );
        }
    };
}
pub(crate) use read_next_error_tag;

impl ValueDeserializer {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read_wasm_module_transfer(&self) -> MaybeDirectHandle<JSObject> {
        let mut transfer_id: u32 = 0;
        let mut module_value = Local::<Value>::new();
        if !self.read_varint_u32().to(transfer_id.p())
            || self.delegate.is_null()
            || !self.delegate.dyn_get_wasm_module_from_id(self.isolate.cast(), transfer_id).to_local_2(module_value.p())
        {
            let isolate = self.isolate;
            if isolate.has_exception() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let module = cast::<JSObject, Object, _, DirectHandle<JSObject>>(Utils::open_direct_handle_data(
            module_value.deref().cast(),
        ));
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_object(module));
        MaybeDirectHandle::from_direct_handle(module)
    }

    pub unsafe fn read_wasm_memory(&self) -> MaybeDirectHandle<WasmMemoryObject> {
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut maximum_pages: i32 = 0;
        if !self.read_zig_zag().to(maximum_pages.p()) {
            return MaybeDirectHandle::new();
        }
        let mut memory64_byte: u8 = 0;
        if !self.read_byte(memory64_byte.p()) {
            return MaybeDirectHandle::new();
        }
        if memory64_byte > 1 {
            return MaybeDirectHandle::new();
        }
        let address_type: AddressType = if memory64_byte != 0 { AddressType::I64 } else { AddressType::I32 };
        // Validate maximum_pages.
        let max_supported_pages: usize =
            if matches!(address_type, AddressType::I64) { SPEC_MAX_MEMORY64_PAGES } else { SPEC_MAX_MEMORY32_PAGES };
        if maximum_pages != WasmMemoryObject::NO_MAXIMUM
            && (maximum_pages < 0 || maximum_pages as usize > max_supported_pages)
        {
            return MaybeDirectHandle::new();
        }
        // A shared JSArrayBuffer is required and can only be deserialized via a
        // delegate. Check this before allocating an incomplete WasmMemoryObject and
        // adding it to the ID map.
        if self.delegate.is_null() {
            return MaybeDirectHandle::new();
        }
        // To break a cycle on deserialization, we first allocate the
        // `WasmMemoryObject`, then read the `JSArrayBuffer`, then link the two.
        // backing store
        let result = WasmMemoryObject::make(
            self.isolate,
            MaybeDirectHandle::new(),
            shared_ptr::from_ptrrtcvoid(Ptr::null()),
            maximum_pages,
            address_type,
            MaybeDirectHandle::new(),
        );
        self.add_object_with_id(id, DirectHandle::from_direct_handle_wasm_memory_object(result));
        // Now read the AB.
        let mut buffer_object = DirectHandle::<Object, Handle<Object>>::new();
        if !self.read_object_internal().to_handle_direct_handle_ptr(buffer_object.p()) {
            return MaybeDirectHandle::new();
        }
        if !is_js_array_buffer(buffer_object.deref_object()) {
            return MaybeDirectHandle::new();
        }
        let buffer = cast::<JSArrayBuffer, Object, _, DirectHandle<JSArrayBuffer>>(buffer_object);
        if !*buffer.is_shared().to_ref() {
            return MaybeDirectHandle::new();
        }
        // If the memory was grown in the meantime, the JSArrayBuffer we just read
        // might be stale. In that case, we don't link it to the WasmMemoryObject, so
        // the first access to the `buffer` property will create a fresh
        // JSArrayBuffer with the correct length.
        // We use get_byte_length() here because for resizable shared buffers,
        // byte_length() will trigger a DCHECK.
        rt::scoped!(shared_ptr<BackingStore>, backing_store = buffer.get_backing_store());
        // Update the managed backing store first.
        result.managed_backing_store().set_managed_object::<{ TypeIdForManaged::<BackingStore>::VALUE as u32 }>(
            shared_ptr::new_copy(backing_store),
            self.isolate,
            backing_store.byte_length(MEMORY_ORDER_RELAXED),
        );
        // Register the memory object in the isolate and the isolate in the global
        // registry for the backing store. This must happen before we check if the
        // buffer is stale. If it grows between the registration and the check, we
        // will see it's stale. If it grows after the check, we will receive a
        // broadcast and refresh the buffer on the next access.
        GlobalBackingStoreRegistry::add_shared_wasm_memory_object(
            self.isolate,
            shared_ptr::new_copy(backing_store),
            result,
        );
        if buffer.get_byte_length() >= backing_store.byte_length(MEMORY_ORDER_RELAXED) {
            // Link the two.
            WasmMemoryObject::set_new_buffer(self.isolate, result, buffer);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }
}

/// Throws a generic "deserialization failed" exception by default, unless a more
/// specific exception has already been thrown.
pub unsafe fn throw_deserialization_exception_if_none_pending(isolate: Ptr<Isolate>) {
    if !isolate.has_exception() {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_error(MessageTemplate::DataCloneDeserializationError).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
    }
    rt::dcheck!(isolate.has_exception());
}

#[cfg(not(feature = "libv8.so"))]
impl ValueDeserializer {
    pub unsafe fn read_shared_object(&self) -> MaybeDirectHandle<HeapObject> {
        stack_check!(self.isolate, MaybeDirectHandle::<HeapObject>::new());
        rt::dcheck!(self.version >= 15);
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let mut shared_object_id: u32 = 0;
        if !self.read_varint_u32().to(shared_object_id.p()) {
            let isolate = self.isolate;
            if isolate.has_exception() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        if self.delegate.is_null() {
            throw_deserialization_exception_if_none_pending(self.isolate);
            return MaybeDirectHandle::new();
        }
        if self.shared_object_conveyor.is_null() {
            let conveyor = self.delegate.dyn_get_shared_value_conveyor(self.isolate.cast());
            if conveyor.is_null() {
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            self.m().shared_object_conveyor = conveyor.private.get();
        }
        let shared_object = <DirectHandle<HeapObject>>::with_object_heap_object(
            self.shared_object_conveyor.get_persisted(shared_object_id),
            self.isolate,
        );
        rt::dcheck!(is_shared(TaggedObject::from_tagged_impl(shared_object.deref_heap_object().base)));
        self.add_object_with_id(id, cast::<JSReceiver, HeapObject, _, _>(shared_object));
        MaybeDirectHandle::from_direct_handle(shared_object)
    }

    pub unsafe fn read_host_object(&self) -> MaybeDirectHandle<JSObject> {
        if self.delegate.is_null() {
            return MaybeDirectHandle::new();
        }
        stack_check!(self.isolate, MaybeDirectHandle::<JSObject>::new());
        let id = self.next_id;
        self.m().next_id = id.wrapping_add(1);
        let v8_isolate = self.isolate.cast::<v8_isolate::Isolate>();
        let mut object = Local::<v8_object::Object>::new();
        if !self.delegate.dyn_read_host_object(v8_isolate).to_local(object.p()) {
            let isolate = self.isolate;
            if isolate.has_exception() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let js_object =
            cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(Utils::open_direct_handle_object(object.deref()));
        self.add_object_with_id(id, DirectHandle::from_direct_handle_js_object(js_object));
        MaybeDirectHandle::from_direct_handle(js_object)
    }
}

/// Copies a vector of property values into an object, given the map that should
/// be used.
pub unsafe fn commit_properties(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    map: DirectHandle<Map>,
    properties: Vector<DirectHandle<Object, Handle<Object>>>,
) {
    JSObject::allocate_storage_for_map(isolate, object, map);
    // DCHECK(!object->map()->is_dictionary_map());
    let descriptors = object.map().instance_descriptors();
    let range = InternalIndexRange::new(properties.size());
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        // Initializing store.
        object.write_to_field(i, descriptors.get_details(i), (*properties.index(i.raw_value())).deref_object());
        begin.inc();
    }
}

pub unsafe fn is_valid_object_key(value: TaggedObject, isolate: Ptr<Isolate>) -> bool {
    if is_smi_object(value) {
        return true;
    }
    let instance_type = cast::<HeapObject, Object, _, TaggedHeapObject>(value).map().instance_type();
    is_name(instance_type) || instance_type::is_heap_number(instance_type)
}

impl ValueDeserializer {
    /// Reads key-value pairs into the object until the specified end tag is
    /// encountered. If successful, returns the number of properties read.
    pub unsafe fn read_js_object_properties(
        &self,
        object: DirectHandle<JSObject>,
        end_tag: SerializationTag,
        can_use_transitions: bool,
    ) -> Maybe<u32> {
        let mut num_properties: u32 = 0;
        // Fast path (following map transitions).
        if can_use_transitions {
            let mut transitioning = true;
            let mut map = <DirectHandle<Map>>::with_object(object.map(), self.isolate);
            // DCHECK(!map->is_dictionary_map());
            // DCHECK_EQ(0, map->instance_descriptors()->number_of_descriptors());
            rt::scoped!(DirectHandleVector<Object, Handle<Object>>, properties = DirectHandleVector::<Object, Handle<Object>>::new(self.isolate));
            properties.reserve(8);
            while transitioning {
                // If there are no more properties, finish.
                let mut tag: SerializationTag = 0;
                if !self.peek_tag().to(tag.p()) {
                    return nothing::<u32>();
                }
                if tag == end_tag {
                    self.consume_tag(end_tag);
                    commit_properties(self.isolate, object, map, vector_of(properties.p()).to_vector());
                    let _cmp = properties.size() < u32::MAX as usize;
                    rt::check!(_cmp, v8_fatal, c"properties.size() < std::numeric_limits<uint32_t>::max()");
                    return just(properties.size() as u32);
                }
                // Determine the key to be used and the target map to transition to, if
                // possible. Transitioning may abort if the key is not a string, or if no
                // transition was found.
                let mut key = DirectHandle::<Object, Handle<Object>>::new();
                let mut target = <DirectHandle<Map>>::new();
                let mut transition_was_found = false;
                let start_position = self.position;
                let mut byte_length: u32 = 0;
                if !self.read_tag().to(tag.p()) || !self.read_varint_u32().to(byte_length.p()) {
                    return nothing::<u32>();
                }
                let expected_transition = pair::<DirectHandle<String>, DirectHandle<Map>>::new();
                let transitions = TransitionsAccessor::new(self.isolate, map.deref(), false);
                if tag == serialization_tag::ONE_BYTE_STRING {
                    let mut key_chars = Vector::<u8>::new();
                    if self.read_raw_bytes(byte_length as usize).to_ptr(key_chars.p()) {
                        expected_transition.assign_move_(Ptr::to(&mut transitions.expected_transition(key_chars)));
                    }
                } else if tag == serialization_tag::TWO_BYTE_STRING {
                    let mut key_chars = Vector::<u16>::new();
                    if self.read_raw_two_bytes(byte_length as usize).to_ptr(key_chars.p()) {
                        expected_transition.assign_move_(Ptr::to(&mut transitions.expected_transition(key_chars)));
                    }
                } else if tag == serialization_tag::UTF8_STRING {
                    let mut key_chars = Vector::<u8>::new();
                    // For ASCII strings, the UTF-8 byte length equals the character
                    // length, so an ASCII string cannot exceed String::MAX_LENGTH.
                    // Non-ASCII or overly long strings fall back to ReadObject() below.
                    if byte_length <= String::MAX_LENGTH
                        && self.read_raw_bytes(byte_length as usize).to_ptr(key_chars.p())
                        && String::is_ascii_2(key_chars.begin(), byte_length)
                    {
                        expected_transition.assign_move_(Ptr::to(&mut transitions.expected_transition(key_chars)));
                    }
                }
                if !expected_transition.first.is_null() {
                    transition_was_found = true;
                    key = DirectHandle::<Object, Handle<Object>>::from_direct_handle(expected_transition.first);
                    target = expected_transition.second;
                }
                if !transition_was_found {
                    self.m().position = start_position;
                    if !self.read_object().to_handle_direct_handle_ptr(key.p())
                        || !is_valid_object_key(key.deref_object(), self.isolate)
                    {
                        return nothing::<u32>();
                    }
                    if heap_object::is_string(key.deref_object()) {
                        key = DirectHandle::<Object, Handle<Object>>::from_direct_handle(
                            self.isolate
                                .factory()
                                .internalize_string_direct_handle_string(cast::<String, Object, _, _>(key)),
                        );
                        // Don't reuse |transitions| because it could be stale.
                        transitioning = Ptr::to(&mut TransitionsAccessor::new(self.isolate, map.deref(), false))
                            .find_transition_to_field(cast::<String, Object, _, _>(key))
                            .to_handle_direct_handle(target.p());
                    } else {
                        transitioning = false;
                    }
                }
                // Read the value that corresponds to it.
                let mut value = DirectHandle::<Object, Handle<Object>>::new();
                if !self.read_object().to_handle_direct_handle_ptr(value.p()) {
                    return nothing::<u32>();
                }
                // If still transitioning and the value fits the field representation
                // (though generalization may be required), store the property value so
                // that we can copy them all at once. Otherwise, stop transitioning.
                if transitioning {
                    // Deserializaton of |value| might have deprecated current |target|,
                    // ensure we are working with the up-to-date version.
                    target = Map::update(self.isolate, target);
                    if !target.is_dictionary_map() {
                        let descriptor = InternalIndex::new(properties.size());
                        let details = target.instance_descriptors().get_details(descriptor);
                        let expected_representation = details.representation();
                        if Object::fits_representation(value.deref_object(), expected_representation, true) {
                            if expected_representation.is_heap_object()
                                && !FieldType::now_contains(
                                    target.instance_descriptors().get_field_type(descriptor),
                                    value,
                                )
                            {
                                let value_type =
                                    Object::optimal_type(value.deref_object(), self.isolate, expected_representation);
                                MapUpdater::generalize_field_isolate(
                                    self.isolate,
                                    target,
                                    descriptor,
                                    details.constness(),
                                    expected_representation,
                                    value_type,
                                );
                            }
                            // DCHECK(FieldType::now_contains(target->instance_descriptors()->get_field_type(descriptor), value));
                            properties.push_back(value);
                            map = target;
                            continue;
                        }
                    }
                    transitioning = false;
                }
                // Fell out of transitioning fast path. Commit the properties gathered so
                // far, and then start setting properties slowly instead.
                rt::dcheck!(!transitioning);
                let _cmp = properties.size() < u32::MAX as usize;
                rt::check!(_cmp, v8_fatal, c"properties.size() < std::numeric_limits<uint32_t>::max()");
                check!(!map.is_dictionary_map(), c"!map->is_dictionary_map()");
                commit_properties(self.isolate, object, map, vector_of(properties.p()).to_vector());
                num_properties = properties.size() as u32;
                // We checked earlier that is_valid_object_key(key).
                rt::local!(
                    PropertyKey,
                    lookup_key = PropertyKey::construct_direct_handle_2::<Object>(self.isolate, key)
                );
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        self.isolate,
                        DirectHandle::from_direct_handle_js_object(object),
                        *lookup_key,
                        LookupIteratorConfiguration::OWN
                    )
                );
                if !matches!(it.state(), LookupIteratorState::NOT_FOUND)
                    || JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        NONE,
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    )
                    .is_null()
                {
                    return nothing::<u32>();
                }
                num_properties = num_properties.wrapping_add(1);
            }
            // At this point, transitioning should be done, but at least one property
            // should have been written (in the zero-property case, there is an early
            // return).
            rt::dcheck!(!transitioning);
            rt::dcheck!(num_properties >= 1);
        }
        // Slow path.
        loop {
            {
                let mut tag: SerializationTag = 0;
                if !self.peek_tag().to(tag.p()) {
                    return nothing::<u32>();
                }
                if tag == end_tag {
                    self.consume_tag(end_tag);
                    return just_copy(num_properties);
                }
                let mut key = DirectHandle::<Object, Handle<Object>>::new();
                if !self.read_object().to_handle_direct_handle_ptr(key.p())
                    || !is_valid_object_key(key.deref_object(), self.isolate)
                {
                    return nothing::<u32>();
                }
                let mut value = DirectHandle::<Object, Handle<Object>>::new();
                if !self.read_object().to_handle_direct_handle_ptr(value.p()) {
                    return nothing::<u32>();
                }
                // We checked earlier that is_valid_object_key(key).
                rt::local!(
                    PropertyKey,
                    lookup_key = PropertyKey::construct_direct_handle_2::<Object>(self.isolate, key)
                );
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        self.isolate,
                        DirectHandle::from_direct_handle_js_object(object),
                        *lookup_key,
                        LookupIteratorConfiguration::OWN
                    )
                );
                if !matches!(it.state(), LookupIteratorState::NOT_FOUND)
                    || JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        NONE,
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    )
                    .is_null()
                {
                    return nothing::<u32>();
                }
            }
            num_properties = num_properties.wrapping_add(1);
        }
    }

    /// Manipulating the map from IDs to reified objects.
    pub unsafe fn has_object_with_id(&self, id: u32) -> bool {
        id < *Ptr::to(&mut self.id_map.ulength()).value_move() && !is_the_hole_object(self.id_map.get(id))
    }

    pub unsafe fn get_object_with_id(&self, id: u32) -> MaybeDirectHandle<JSReceiver> {
        if id >= *Ptr::to(&mut self.id_map.ulength()).value_move() {
            return MaybeDirectHandle::new();
        }
        let value = self.id_map.get(id);
        if is_the_hole_object(value) {
            return MaybeDirectHandle::new();
        }
        rt::dcheck!(heap_object::is_js_receiver(value));
        MaybeDirectHandle::from_direct_handle(<DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(value),
            self.isolate,
        ))
    }

    pub unsafe fn add_object_with_id(&self, id: u32, object: DirectHandle<JSReceiver>) {
        rt::dcheck!(!self.has_object_with_id(id));
        let new_array = <DirectHandle<FixedArray>>::from_handle(FixedArray::set_and_grow_handle(
            self.isolate,
            self.id_map,
            id,
            DirectHandle::from_direct_handle_js_receiver(object),
        ));
        // If the dictionary was reallocated, update the global handle.
        if !new_array.is_identical_to(self.id_map) {
            GlobalHandles::destroy_with_location(self.id_map.base.location());
            self.m().id_map = self.isolate.global_handles().create(new_array.deref());
        }
    }
}

pub unsafe fn set_properties_from_key_value_pairs(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    data: Ptr<DirectHandle<Object, Handle<Object>>>,
    num_properties: u32,
) -> Maybe<bool> {
    let mut i: u32 = 0;
    while i < 2u32.wrapping_mul(num_properties) {
        {
            let key = *data.offset(i as isize);
            if !is_valid_object_key(key.deref_object(), isolate) {
                return nothing::<bool>();
            }
            let value = *data.offset((i + 1) as isize);
            rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(object),
                    *lookup_key,
                    LookupIteratorConfiguration::OWN
                )
            );
            if !matches!(it.state(), LookupIteratorState::NOT_FOUND)
                || JSObject::define_own_property_ignore_attributes_object_direct_handle(
                    it,
                    value,
                    NONE,
                    AccessorInfoHandling::DONT_FORCE_FIELD,
                    EnforceDefineSemantics::Set,
                )
                .is_null()
            {
                return nothing::<bool>();
            }
        }
        i = i.wrapping_add(2);
    }
    just(true)
}

impl ValueDeserializer {
    /// Reads an object, consuming the entire buffer.
    ///
    /// This is required for the legacy "version 0" format, which did not allow
    /// reference deduplication, and instead relied on a "stack" model for
    /// deserializing, with the contents of objects and arrays provided first.
    pub unsafe fn read_object_using_entire_buffer_for_legacy_format(&self) -> MaybeDirectHandle<Object> {
        rt::dcheck!(self.version == 0);
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        rt::scoped!(DirectHandleVector<Object, Handle<Object>>, stack = DirectHandleVector::<Object, Handle<Object>>::new(self.isolate));
        while self.position < self.end {
            let mut tag: SerializationTag = 0;
            if !self.peek_tag().to(tag.p()) {
                break;
            }
            let mut new_object = DirectHandle::<Object, Handle<Object>>::new();
            match tag {
                serialization_tag::END_JS_OBJECT => {
                    self.consume_tag(serialization_tag::END_JS_OBJECT);
                    // JS Object: Read the last 2*n values from the stack and use them as
                    // key-value pairs.
                    let mut num_properties: u32 = 0;
                    if !self.read_varint_u32().to(num_properties.p()) || stack.size() / 2 < num_properties as usize {
                        self.isolate.throw(
                            TaggedObject::from_tagged_impl(
                                self.isolate
                                    .factory()
                                    .new_error(MessageTemplate::DataCloneDeserializationError)
                                    .deref()
                                    .base
                                    .base,
                            ),
                            Ptr::null(),
                            false,
                        );
                        return MaybeDirectHandle::new();
                    }
                    let begin_properties = stack.size().wrapping_sub(2 * num_properties as usize);
                    let js_object = <DirectHandle<JSObject>>::from_handle(self.isolate.factory().new_js_object(
                        DirectHandle::from_handle(self.isolate.object_function()),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    if num_properties != 0
                        && !set_properties_from_key_value_pairs(
                            self.isolate,
                            js_object,
                            stack.index_mut(begin_properties),
                            num_properties,
                        )
                        .from_maybe(Ptr::to(&mut false))
                    {
                        throw_deserialization_exception_if_none_pending(self.isolate);
                        return MaybeDirectHandle::new();
                    }
                    stack.resize(begin_properties);
                    new_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(js_object);
                }
                serialization_tag::END_SPARSE_JS_ARRAY => {
                    self.consume_tag(serialization_tag::END_SPARSE_JS_ARRAY);
                    // Sparse JS Array: Read the last 2*|num_properties| from the stack.
                    let mut num_properties: u32 = 0;
                    let mut length: u32 = 0;
                    if !self.read_varint_u32().to(num_properties.p())
                        || !self.read_varint_u32().to(length.p())
                        || stack.size() / 2 < num_properties as usize
                    {
                        self.isolate.throw(
                            TaggedObject::from_tagged_impl(
                                self.isolate
                                    .factory()
                                    .new_error(MessageTemplate::DataCloneDeserializationError)
                                    .deref()
                                    .base
                                    .base,
                            ),
                            Ptr::null(),
                            false,
                        );
                        return MaybeDirectHandle::new();
                    }
                    let js_array = <DirectHandle<JSArray>>::from_handle(self.isolate.factory().new_js_array(
                        0,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        AllocationType::Young,
                    ));
                    maybe_return_null!(JSArray::set_length_isolate(self.isolate, js_array, length));
                    let begin_properties = stack.size().wrapping_sub(2 * num_properties as usize);
                    if num_properties != 0
                        && !set_properties_from_key_value_pairs(
                            self.isolate,
                            DirectHandle::from_direct_handle_js_array(js_array),
                            stack.index_mut(begin_properties),
                            num_properties,
                        )
                        .from_maybe(Ptr::to(&mut false))
                    {
                        throw_deserialization_exception_if_none_pending(self.isolate);
                        return MaybeDirectHandle::new();
                    }
                    stack.resize(begin_properties);
                    new_object = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array(js_array);
                }
                serialization_tag::END_DENSE_JS_ARRAY => {
                    // This was already broken in Chromium, and apparently wasn't missed.
                    self.isolate.throw(
                        TaggedObject::from_tagged_impl(
                            self.isolate
                                .factory()
                                .new_error(MessageTemplate::DataCloneDeserializationError)
                                .deref()
                                .base
                                .base,
                        ),
                        Ptr::null(),
                        false,
                    );
                    return MaybeDirectHandle::new();
                }
                _ => {
                    if !self.read_object().to_handle_direct_handle_ptr(new_object.p()) {
                        return MaybeDirectHandle::new();
                    }
                }
            }
            stack.push_back(new_object);
        }
        self.m().position = self.end;
        if stack.size() != 1 {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_error(MessageTemplate::DataCloneDeserializationError).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle_2(
            scope.close_and_escape_direct_handle::<_, _, TaggedObject>(*stack.index_mut(0)),
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/value_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
