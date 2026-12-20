// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/value-serializer.cc, src/objects/value-serializer.h

use crate::instance_types;
use crate::include::{v8_isolate, v8_object, v8_wasm};
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_data::Data;
use crate::include::v8_internal::SMI_VALUE_SIZE;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{
    Maybe, NULL_MAYBE, just, just_move, nothing, nothing_2, nothing_3, nothing_5, nothing_6, nothing_bool, nothing_f64,
    nothing_i32, nothing_should_throw,
};
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::{
    SharedImmutableArrayBufferMode, SharedValueConveyor, ValueDeserializerDelegate, ValueDeserializerDelegateVtable,
    ValueSerializerDelegate, ValueSerializerDelegateVtable,
};
use crate::lib::algorithm::find_ptr___wrap_iter;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{eq_wrap_iter, sub_wrap_iter_ptr_ptr___wrap_iter};
use crate::lib::math::isnan_f64;
use crate::lib::memory::shared_ptr;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{PairStringDirectHandleMap, make_pair, pair};
use crate::lib::vector::VectorBackingStore_2;
use crate::opaque::{HeapObjectSizeTag, InitializedFlagTag, ResizableFlagTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitFieldBool0U32, BitFieldBool1U32};
use crate::src::base::flags::{Flags, FlagsPropertyHandlerFlags};
use crate::src::base::logging::{check, check_eq_4, unreachable, v8_fatal};
use crate::src::base::platform::memory::{free, realloc};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list};
use crate::src::common::assert_scope::{DisallowJavascriptExecution, PerThreadAssertScopeEmpty};
use crate::src::common::globals::{
    AllocationHint, AllocationType, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, MinimumCapacity,
    NewJSObjectType, ShouldThrow, StoreOrigin,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u32;
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::execution::isolate::{Isolate, maybe_return, maybe_return_null, stack_check};
use crate::src::execution::messages::{ErrorUtils, FrameSkipMode, MessageFormatter, MessageLocation, StackTraceCollection};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleHeapNumber, DirectHandleString, DirectHandleVector, Handle, HandleScope,
    direct_handle_tagged,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::{heap_object, instance_type};
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    Dictionary, NumberDictionaryBaseShape, SimpleNumberDictionary, SimpleNumberDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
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
use crate::src::objects::js_collection::{JSCollection, JSMap, JSSet};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSDate, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::managed::{CppGCManaged, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{
    EnforceDefineSemantics, Object, WriteBarrierMode, is_callable_heap_object, is_special_receiver_instance_type,
};
use crate::src::objects::oddball::{False, Null, Oddball, True, Undefined};
use crate::src::objects::oddball_predicates::{is_false_object, is_the_hole_object, is_true_object, is_undefined_object};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{DONT_ENUM, ENUMERABLE_STRINGS, FROZEN, NONE, PropertyLocation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, InternalizedString, SeqTwoByteString, String};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::src::regexp::regexp::RegExp;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::utils::identity_map::IdentityMapZoneAllocationPolicy;
use crate::src::wasm::wasm_limits::{SPEC_MAX_MEMORY32_PAGES, SPEC_MAX_MEMORY64_PAGES};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmModuleObject};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

/// *
/// Writes V8 objects in a binary format that allows the objects to be cloned
/// according to the HTML structured clone algorithm.
///
/// Format is based on Blink's previous serialization logic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer {
    pub isolate: *mut Isolate,
    pub delegate: *mut ValueSerializerDelegate,
    pub buffer: *mut u8,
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
    pub shared_object_conveyor: *mut SharedObjectConveyorHandles,
    pub share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    pub shared_immutable_backing_stores: VectorBackingStore_2,
}

impl ValueSerializer {
    #[inline]
    pub unsafe fn release_shared_immutable_backing_stores(ret: *mut VectorBackingStore_2, this: *mut Self) {
        *ret = VectorBackingStore_2::new_move(&raw mut (*this).shared_immutable_backing_stores);
    }
}

/// Deserializes values from data written with ValueSerializer, or a compatible
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer {
    pub isolate: *mut Isolate,
    pub delegate: *mut ValueDeserializerDelegate,
    pub position: *const u8,
    pub end: *const u8,
    pub version: u32,
    pub next_id: u32,
    pub version_13_broken_data_mode: bool,
    pub suppress_deserialization_errors: bool,
    /// Always global handles.
    pub id_map: Handle<FixedArray>,
    pub array_buffer_transfer_map: MaybeHandle<SimpleNumberDictionary>,
    /// The conveyor used to keep shared objects alive.
    pub shared_object_conveyor: *const SharedObjectConveyorHandles,
    pub shared_immutable_backing_stores: VectorBackingStore_2,
}

impl ValueDeserializer {
    /// Reads the underlying wire format version. Likely mostly to be useful to
    /// legacy code reading old wire format versions. Must be called after
    /// read_header.
    #[inline]
    pub unsafe fn get_wire_format_version(this: *const Self) -> u32 { (*this).version }

    #[inline]
    pub unsafe fn set_shared_immutable_backing_stores(this: *mut Self, stores: *mut VectorBackingStore_2) {
        VectorBackingStore_2::assign_move_move(&raw mut (*this).shared_immutable_backing_stores, stores);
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
        this: *mut Self,
        isolate: *mut Isolate,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        Self::construct_with_delegate(
            this,
            isolate,
            std::ptr::null_mut::<ValueSerializerDelegate>(),
            share_immutable_array_buffer,
        );
    }

    pub unsafe fn construct_with_delegate(
        this: *mut Self,
        isolate: *mut Isolate,
        delegate: *mut ValueSerializerDelegate,
        share_immutable_array_buffer: SharedImmutableArrayBufferMode,
    ) {
        (*this).isolate = isolate;
        (*this).delegate = delegate;
        (*this).buffer = std::ptr::null_mut::<u8>();
        (*this).buffer_size = 0;
        (*this).buffer_capacity = 0;
        (*this).has_custom_host_objects = false;
        (*this).treat_array_buffer_views_as_host_objects = false;
        (*this).out_of_memory = false;
        Zone::construct(&raw mut (*this).zone, Isolate::allocator(isolate), c"ValueSerializer".as_ptr());
        (*this).id_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            Isolate::heap(isolate),
            ZoneAllocationPolicy::with_zone(&raw mut (*this).zone),
        );
        (*this).next_id = 0;
        (*this).array_buffer_transfer_map = IdentityMapZoneAllocationPolicy::<u32>::new(
            Isolate::heap(isolate),
            ZoneAllocationPolicy::with_zone(&raw mut (*this).zone),
        );
        (*this).shared_object_conveyor = std::ptr::null_mut::<SharedObjectConveyorHandles>();
        (*this).share_immutable_array_buffer = share_immutable_array_buffer;
        (*this).shared_immutable_backing_stores = VectorBackingStore_2::new();
        if !(*this).delegate.is_null() {
            let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
            (*this).has_custom_host_objects = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
                .has_custom_host_object)((*this).delegate, v8_isolate);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).buffer.is_null() {
            if !(*this).delegate.is_null() {
                ((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).free_buffer_memory)(
                    (*this).delegate,
                    (*this).buffer as *mut rt::c_void,
                );
            } else {
                free((*this).buffer as *mut rt::c_void);
            }
        }
        VectorBackingStore_2::destroy_2(&raw mut (*this).shared_immutable_backing_stores);
        IdentityMapZoneAllocationPolicy::<u32>::destroy(&raw mut (*this).array_buffer_transfer_map);
        IdentityMapZoneAllocationPolicy::<u32>::destroy(&raw mut (*this).id_map);
        Zone::destroy(&raw mut (*this).zone);
    }

    /// Writes out a header, which includes the format version.
    pub unsafe fn write_header(this: *mut Self) {
        Self::write_tag(this, serialization_tag::VERSION);
        Self::write_varint_u32(this, LATEST_VERSION);
    }

    /// Indicate whether to treat ArrayBufferView objects as host objects,
    /// i.e. pass them to Delegate::write_host_object. This should not be
    /// called when no Delegate was passed.
    ///
    /// The default is not to treat ArrayBufferViews as host objects.
    pub unsafe fn set_treat_array_buffer_views_as_host_objects(this: *mut Self, mode: bool) {
        (*this).treat_array_buffer_views_as_host_objects = mode;
    }

    /// Writing the wire format.
    pub unsafe fn write_tag(this: *mut Self, tag: SerializationTag) {
        let mut raw_tag = tag;
        Self::write_raw_bytes(this, &raw mut raw_tag as *const rt::c_void, size_of::<u8>());
    }

    pub unsafe fn write_varint_u8(this: *mut Self, mut value: u8) {
        // Writes an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        let mut stack_buffer = rt::room!([u8; 2]);
        let mut next_byte = &raw mut stack_buffer[0];
        loop {
            *next_byte = (value & 0x7F) | 0x80;
            next_byte = next_byte.add(1);
            value >>= 7;
            if value == 0 {
                break;
            }
        }
        *next_byte.sub(1) &= 0x7F;
        Self::write_raw_bytes(
            this,
            &raw mut stack_buffer as *const rt::c_void,
            rt::ptr_diff(next_byte, &raw mut stack_buffer as *const u8) as usize,
        );
    }

    pub unsafe fn write_varint_u32(this: *mut Self, mut value: u32) {
        // Writes an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        rt::local!(stack_buffer, [u8; 5]);
        let mut next_byte = &raw mut (*stack_buffer)[0];
        loop {
            *next_byte = ((value & 0x7F) | 0x80) as u8;
            next_byte = next_byte.add(1);
            value >>= 7;
            if value == 0 {
                break;
            }
        }
        *next_byte.sub(1) &= 0x7F;
        Self::write_raw_bytes(
            this,
            stack_buffer as *const rt::c_void,
            rt::ptr_diff(next_byte, stack_buffer as *const u8) as usize,
        );
    }

    pub unsafe fn write_varint_usize(this: *mut Self, mut value: usize) {
        // Writes an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        rt::local!(stack_buffer, [u8; 10]);
        let mut next_byte = &raw mut (*stack_buffer)[0];
        loop {
            *next_byte = ((value & 0x7F) | 0x80) as u8;
            next_byte = next_byte.add(1);
            value >>= 7;
            if value == 0 {
                break;
            }
        }
        *next_byte.sub(1) &= 0x7F;
        Self::write_raw_bytes(
            this,
            stack_buffer as *const rt::c_void,
            rt::ptr_diff(next_byte, stack_buffer as *const u8) as usize,
        );
    }

    pub unsafe fn write_zig_zag(this: *mut Self, value: i32) {
        // Writes a signed integer as a varint using ZigZag encoding (i.e. 0 is
        // encoded as 0, -1 as 1, 1 as 2, -2 as 3, and so on).
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        // Note that this implementation relies on the right shift being arithmetic.
        Self::write_varint_u32(this, ((value << 1) ^ value.wrapping_shr((8 * size_of::<i32>() - 1) as u32)) as u32);
    }

    pub unsafe fn write_double(this: *mut Self, mut value: f64) {
        // Warning: this uses host endianness.
        Self::write_raw_bytes(this, &raw mut value as *const rt::c_void, size_of::<f64>());
    }

    pub unsafe fn write_one_byte_string(this: *mut Self, chars: ConstVector<u8>) {
        Self::write_varint_u32(this, chars.length() as u32);
        Self::write_raw_bytes(this, chars.begin() as *const rt::c_void, chars.length() as usize * size_of::<u8>());
    }

    pub unsafe fn write_two_byte_string(this: *mut Self, chars: ConstVector<u16>) {
        // Warning: this uses host endianness.
        Self::write_varint_u32(this, (chars.length() as usize).wrapping_mul(size_of::<u16>()) as u32);
        Self::write_raw_bytes(
            this,
            chars.begin() as *const rt::c_void,
            (chars.length() as usize).wrapping_mul(size_of::<u16>()),
        );
    }

    pub unsafe fn write_bigint_contents(this: *mut Self, bigint: Tagged<BigInt>) {
        let bitfield = BigInt::get_bitfield_for_serialization(bigint.arrow());
        let bytelength = BigInt::digits_byte_length_for_bitfield(bitfield);
        Self::write_varint_u32(this, bitfield);
        let mut dest = std::ptr::null_mut::<u8>();
        if Maybe::<*mut u8>::to(&Self::reserve_raw_bytes(this, bytelength), &raw mut dest) {
            BigInt::serialize_digits(bigint.arrow(), dest, bytelength);
        }
    }

    pub unsafe fn write_raw_bytes(this: *mut Self, source: *const rt::c_void, length: usize) {
        let mut dest = std::ptr::null_mut::<u8>();
        if Maybe::<*mut u8>::to(&Self::reserve_raw_bytes(this, length), &raw mut dest) && length > 0 {
            rt::memcpy(dest as *mut rt::c_void, source, length);
        }
    }

    pub unsafe fn reserve_raw_bytes(this: *mut Self, bytes: usize) -> Maybe<*mut u8> {
        let old_size = (*this).buffer_size;
        let new_size = old_size.wrapping_add(bytes);
        if new_size > (*this).buffer_capacity {
            let mut ok = false;
            if !Maybe::<bool>::to(&Self::expand_buffer(this, new_size), &raw mut ok) {
                return nothing_3::<u8>();
            }
        }
        (*this).buffer_size = new_size;
        just_move::<*mut u8>((*this).buffer.add(old_size))
    }

    /// Managing allocations of the internal buffer.
    pub unsafe fn expand_buffer(this: *mut Self, required_capacity: usize) -> Maybe<bool> {
        let requested_capacity = required_capacity.max((*this).buffer_capacity.wrapping_mul(2)).wrapping_add(64);
        let mut provided_capacity: usize = 0;
        let new_buffer: *mut rt::c_void;
        if !(*this).delegate.is_null() {
            new_buffer = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
                .reallocate_buffer_memory)(
                (*this).delegate,
                (*this).buffer as *mut rt::c_void,
                requested_capacity,
                &raw mut provided_capacity,
            );
        } else {
            new_buffer = realloc((*this).buffer as *mut rt::c_void, requested_capacity);
            provided_capacity = requested_capacity;
        }
        if !new_buffer.is_null() {
            (*this).buffer = new_buffer as *mut u8;
            (*this).buffer_capacity = provided_capacity;
            just_move::<bool>(true)
        } else {
            (*this).out_of_memory = true;
            nothing_bool()
        }
    }

    pub unsafe fn write_byte(this: *mut Self, value: u8) {
        let mut dest = std::ptr::null_mut::<u8>();
        if Maybe::<*mut u8>::to(&Self::reserve_raw_bytes(this, size_of::<u8>()), &raw mut dest) {
            *dest = value;
        }
    }

    /// Publicly exposed wire format writing methods.
    /// These are intended for use within the delegate's write_host_object method.
    pub unsafe fn write_uint32(this: *mut Self, value: u32) { Self::write_varint_u32(this, value); }

    pub unsafe fn write_uint64(this: *mut Self, value: usize) { Self::write_varint_usize(this, value); }

    /// Returns the buffer, allocated via the delegate, and its size.
    /// Caller assumes ownership of the buffer.
    pub unsafe fn release(this: *mut Self) -> pair<*mut u8, usize> {
        let result = make_pair::<*mut u8, usize>((*this).buffer, (*this).buffer_size);
        (*this).buffer = std::ptr::null_mut::<u8>();
        (*this).buffer_size = 0;
        (*this).buffer_capacity = 0;
        result
    }

    /// Marks an ArrayBuffer as havings its contents transferred out of band.
    /// Pass the corresponding JSArrayBuffer in the deserializing context to
    /// ValueDeserializer::transfer_array_buffer.
    pub unsafe fn transfer_array_buffer(this: *mut Self, transfer_id: u32, array_buffer: DirectHandle<JSArrayBuffer>) {
        IdentityMapZoneAllocationPolicy::<u32>::insert(
            &raw mut (*this).array_buffer_transfer_map,
            DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
            transfer_id,
        );
    }

    /// Serializes a V8 object into the buffer.
    pub unsafe fn write_object(this: *mut Self, object: DirectHandle<Object>) -> Maybe<bool> {
        // There is no sense in trying to proceed if we've previously run out of
        // memory. Bail immediately, as this likely implies that some write has
        // previously failed and so the buffer is corrupt.
        if (*this).out_of_memory {
            return Self::throw_if_out_of_memory(this);
        }
        if is_smi_object(object.deref_object()) {
            Self::write_smi(this, cast::<TaggedObject, TaggedSmi, Smi, Object>(object.deref_object()));
            return Self::throw_if_out_of_memory(this);
        }
        let instance_type = Map::instance_type(
            HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object.deref_object()).arrow())
                .arrow(),
        );
        match instance_type {
            instance_types::ODDBALL_TYPE => {
                Self::write_oddball(
                    this,
                    cast::<TaggedObject, Tagged<Oddball>, Oddball, Object>(object.deref_object()),
                );
                Self::throw_if_out_of_memory(this)
            }
            instance_types::HEAP_NUMBER_TYPE => {
                Self::write_heap_number(
                    this,
                    cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(object.deref_object()),
                );
                Self::throw_if_out_of_memory(this)
            }
            instance_types::BIGINT_TYPE => {
                Self::write_bigint(this, cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(object.deref_object()));
                Self::throw_if_out_of_memory(this)
            }
            instance_types::JS_TYPED_ARRAY_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                // Despite being JSReceivers, these have their wrapped buffer serialized
                // first. That makes this logic a little quirky, because it needs to
                // happen before we assign object IDs.
                // TODO(jbroman): It may be possible to avoid materializing a typed
                // array's buffer here.
                let view =
                    cast::<DirectHandle<Object>, DirectHandle<JSArrayBufferView>, JSArrayBufferView, Object>(object);
                if IdentityMapZoneAllocationPolicy::<u32>::find(
                    &raw const (*this).id_map,
                    DirectHandle::<Object>::from_direct_handle_js_array_buffer_view(view),
                )
                .is_null()
                    && !(*this).treat_array_buffer_views_as_host_objects
                {
                    let buffer: DirectHandle<JSArrayBuffer> = if is_js_typed_array(instance_type) {
                        DirectHandle::<JSArrayBuffer>::from_handle(JSTypedArray::get_buffer(
                            cast::<
                                DirectHandle<JSArrayBufferView>,
                                DirectHandle<JSTypedArray>,
                                JSTypedArray,
                                JSArrayBufferView,
                            >(view)
                            .arrow()
                            .arrow()
                            .arrow(),
                            (*this).isolate,
                        ))
                    } else {
                        direct_handle_tagged::<Tagged<JSArrayBuffer>, JSArrayBuffer>(
                            cast::<Tagged<JSArrayBuffer>, Tagged<JSArrayBuffer>, JSArrayBuffer, JSArrayBuffer>(
                                JSArrayBufferView::buffer(view.arrow().arrow().arrow()),
                            ),
                            (*this).isolate,
                        )
                    };
                    if !Self::write_js_receiver(
                        this,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(buffer),
                    )
                    .from_maybe(&false)
                    {
                        return nothing_bool();
                    }
                }
                Self::write_js_receiver(this, DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer_view(view))
            }
            instance_types::WASM_CUSTOM_MAP_TYPE => {
                // Like WASM_STRUCT_TYPE in write_js_receiver: possibly shared, otherwise
                // not serializable.
                if HeapLayout::in_any_shared_space(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                    object.deref_object(),
                )) {
                    return Self::write_shared_object(
                        this,
                        cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(object),
                    );
                }
                Self::throw_data_clone_error_with_arg0(this, MessageTemplate::DataCloneError, object)
            }
            _ => {
                if is_string(instance_type) {
                    Self::write_string(
                        this,
                        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(object),
                    );
                    Self::throw_if_out_of_memory(this)
                } else if is_js_receiver(instance_type) {
                    Self::write_js_receiver(
                        this,
                        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object),
                    )
                } else {
                    Self::throw_data_clone_error_with_arg0(this, MessageTemplate::DataCloneError, object)
                }
            }
        }
    }

    /// Writing V8 objects of various kinds.
    pub unsafe fn write_oddball(this: *mut Self, oddball: Tagged<Oddball>) {
        let tag: SerializationTag = match Oddball::kind(oddball.arrow()) {
            Oddball::UNDEFINED => serialization_tag::UNDEFINED,
            Oddball::FALSE => serialization_tag::FALSE,
            Oddball::TRUE => serialization_tag::TRUE,
            Oddball::NULL => serialization_tag::NULL,
            _ => unreachable!(),
        };
        Self::write_tag(this, tag);
    }

    pub unsafe fn write_smi(this: *mut Self, smi: TaggedSmi) {
        const { assert!(SMI_VALUE_SIZE <= 32, "Expected SMI <= 32 bits.") };
        Self::write_tag(this, serialization_tag::INT32);
        Self::write_zig_zag(this, smi.value());
    }

    pub unsafe fn write_heap_number(this: *mut Self, number: Tagged<HeapNumber>) {
        Self::write_tag(this, serialization_tag::DOUBLE);
        Self::write_double(this, HeapNumber::value(number.arrow()));
    }

    pub unsafe fn write_bigint(this: *mut Self, bigint: Tagged<BigInt>) {
        Self::write_tag(this, serialization_tag::BIGINT);
        Self::write_bigint_contents(this, bigint);
    }

    pub unsafe fn write_string(this: *mut Self, mut string: DirectHandle<String>) {
        string = String::flatten_isolate_string_direct_handle((*this).isolate, string, AllocationType::Young);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const flat) {
            let chars = FlatContent::to_one_byte_vector(&raw const flat);
            Self::write_tag(this, serialization_tag::ONE_BYTE_STRING);
            Self::write_one_byte_string(this, chars);
        } else if FlatContent::is_two_byte(&raw const flat) {
            let chars = FlatContent::to_uc16_vector(&raw const flat);
            let byte_length = (chars.length() as usize).wrapping_mul(size_of::<u16>()) as u32;
            // The existing reading code expects 16-byte strings to be aligned.
            if ((*this).buffer_size.wrapping_add(1).wrapping_add(bytes_needed_for_varint(byte_length)) & 1) != 0 {
                Self::write_tag(this, serialization_tag::PADDING);
            }
            Self::write_tag(this, serialization_tag::TWO_BYTE_STRING);
            Self::write_two_byte_string(this, chars);
        } else {
            unreachable!();
        }
    }

    pub unsafe fn write_js_receiver(this: *mut Self, receiver: DirectHandle<JSReceiver>) -> Maybe<bool> {
        // If the object has already been serialized, just write its ID.
        let find_result = IdentityMapZoneAllocationPolicy::<u32>::find_or_insert(
            &raw mut (*this).id_map,
            DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
        );
        if find_result.already_exists {
            Self::write_tag(this, serialization_tag::OBJECT_REFERENCE);
            Self::write_varint_u32(this, (*find_result.entry).wrapping_sub(1));
            return Self::throw_if_out_of_memory(this);
        }
        // Otherwise, allocate an ID for it.
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        *find_result.entry = id.wrapping_add(1);
        // Eliminate callable and exotic objects, which should not be serialized.
        let instance_type =
            Map::instance_type(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow());
        if is_callable_heap_object(receiver.deref().base)
            || (is_special_receiver_instance_type(instance_type)
                && instance_type != instance_types::JS_SPECIAL_API_OBJECT_TYPE
                && instance_type != instance_types::WASM_STRUCT_TYPE
                && instance_type != instance_types::WASM_ARRAY_TYPE)
        {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
            );
        }
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, nothing_bool());
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        match instance_type {
            instance_types::JS_ARRAY_TYPE => {
                return Self::write_js_array(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSArray>, JSArray, JSReceiver>(receiver),
                );
            }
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
                let js_object =
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(receiver);
                let is_host_object = Self::is_host_object(this, js_object);
                if is_host_object.is_nothing() {
                    return is_host_object;
                }
                if Maybe::<bool>::from_just(&raw const is_host_object) {
                    return Self::write_host_object(this, js_object);
                } else {
                    return Self::write_js_object(this, js_object);
                }
            }
            instance_types::JS_SPECIAL_API_OBJECT_TYPE => {
                return Self::write_host_object(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(receiver),
                );
            }
            instance_types::JS_DATE_TYPE => {
                Self::write_js_date(
                    this,
                    cast::<Tagged<JSReceiver>, Tagged<JSDate>, JSDate, JSReceiver>(receiver.deref()),
                );
                return Self::throw_if_out_of_memory(this);
            }
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                return Self::write_js_primitive_wrapper(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSPrimitiveWrapper>, JSPrimitiveWrapper, JSReceiver>(
                        receiver,
                    ),
                );
            }
            instance_types::JS_REG_EXP_TYPE => {
                Self::write_js_regexp(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSRegExp>, JSRegExp, JSReceiver>(receiver),
                );
                return Self::throw_if_out_of_memory(this);
            }
            instance_types::JS_MAP_TYPE => {
                return Self::write_js_map(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSMap>, JSMap, JSReceiver>(receiver),
                );
            }
            instance_types::JS_SET_TYPE => {
                return Self::write_js_set(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSSet>, JSSet, JSReceiver>(receiver),
                );
            }
            instance_types::JS_ARRAY_BUFFER_TYPE => {
                return Self::write_js_array_buffer(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSArrayBuffer>, JSArrayBuffer, JSReceiver>(receiver),
                );
            }
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
                return Self::throw_data_clone_error(this, MessageTemplate::DataCloneErrorDetachedArrayBuffer);
            }
            instance_types::JS_TYPED_ARRAY_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                return Self::write_js_array_buffer_view(
                    this,
                    cast::<Tagged<JSReceiver>, Tagged<JSArrayBufferView>, JSArrayBufferView, JSReceiver>(
                        receiver.deref(),
                    ),
                );
            }
            instance_types::JS_ERROR_TYPE => {
                let js_error = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(receiver);
                let is_host_object = Self::is_host_object(this, js_error);
                if is_host_object.is_nothing() {
                    return is_host_object;
                }
                if Maybe::<bool>::from_just(&raw const is_host_object) {
                    return Self::write_host_object(this, js_error);
                }
                return Self::write_js_error(this, js_error);
            }
            instance_types::WASM_MODULE_OBJECT_TYPE => {
                return Self::write_wasm_module(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<WasmModuleObject>, WasmModuleObject, JSReceiver>(
                        receiver,
                    ),
                );
            }
            instance_types::WASM_MEMORY_OBJECT_TYPE => {
                return Self::write_wasm_memory(
                    this,
                    cast::<DirectHandle<JSReceiver>, DirectHandle<WasmMemoryObject>, WasmMemoryObject, JSReceiver>(
                        receiver,
                    ),
                );
            }
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => {
                if HeapLayout::in_any_shared_space(receiver.deref().base) {
                    return Self::write_shared_object(
                        this,
                        DirectHandle::<HeapObject>::from_direct_handle_js_receiver(receiver),
                    );
                }
            }
            _ => {}
        }
        Self::throw_data_clone_error_with_arg0(
            this,
            MessageTemplate::DataCloneError,
            DirectHandle::<Object>::from_direct_handle_js_receiver(receiver),
        )
    }

    pub unsafe fn write_js_object(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        let can_serialize_fast = JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver)
            && *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                JSObject::elements(object.arrow().arrow().arrow()).arrow(),
            )) == 0;
        if !can_serialize_fast {
            return Self::write_js_object_slow(this, object);
        }
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
            (*this).isolate,
        );
        Self::write_tag(this, serialization_tag::BEGIN_JS_OBJECT);
        // Write out fast properties as long as they are only data properties and the
        // map doesn't change.
        let mut properties_written: u32 = 0;
        let mut map_changed = false;
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::<Name>::with_object(
                    DescriptorArray::get_key(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), i),
                    (*this).isolate,
                );
                if !is_string_heap_object(key.deref().base) {
                    break 'next;
                }
                let details =
                    DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), i);
                if details.is_dont_enum() {
                    break 'next;
                }
                let mut value = DirectHandle::<Object>::new();
                if !map_changed {
                    map_changed =
                        map.deref()
                            .base
                            .base
                            .ne(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).base.base);
                }
                if !map_changed && matches!(details.location(), PropertyLocation::Field) {
                    let field_index = FieldIndex::for_details(map.deref(), details);
                    value = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        UnionHeapNumberBigInt,
                    >(
                        JSObject::raw_fast_property_at(object.arrow().arrow().arrow(), field_index),
                        (*this).isolate,
                    ));
                } else {
                    // This logic should essentially match write_js_object_properties_slow.
                    // If the property is no longer found, do not serialize it.
                    // This could happen if a getter deleted the property.
                    rt::local!(
                        it = LookupIterator::construct(
                            (*this).isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                            key,
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if !LookupIterator::is_found(it) {
                        break 'next;
                    }
                    if !Object::get_property(it, false).to_handle_direct_handle(&raw mut value) {
                        return nothing_bool();
                    }
                }
                if !Self::write_object(this, DirectHandle::<Object>::from_direct_handle_name(key)).from_maybe(&false)
                    || !Self::write_object(this, value).from_maybe(&false)
                {
                    return nothing_bool();
                }
                properties_written = properties_written.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::write_tag(this, serialization_tag::END_JS_OBJECT);
        Self::write_varint_u32(this, properties_written);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_object_slow(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        Self::write_tag(this, serialization_tag::BEGIN_JS_OBJECT);
        let mut keys = DirectHandle::<FixedArray>::new();
        let mut properties_written: u32 = 0;
        if !KeyAccumulator::get_keys_isolate(
            (*this).isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(object),
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::KeepNumbers,
            false,
            false,
        )
        .to_handle_direct_handle(&raw mut keys)
            || !Maybe::<u32>::to(
                &Self::write_js_object_properties_slow(this, object, keys),
                &raw mut properties_written,
            )
        {
            return nothing_bool();
        }
        Self::write_tag(this, serialization_tag::END_JS_OBJECT);
        Self::write_varint_u32(this, properties_written);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_array(this: *mut Self, array: DirectHandle<JSArray>) -> Maybe<bool> {
        let mut length: u32 = 0;
        Object::to_array_length(JSArray::length(array.arrow().arrow().arrow()).base, &raw mut length);
        // To keep things simple, for now we decide between dense and sparse
        // serialization based on elements kind. A more principled heuristic could
        // count the elements, but would need to take care to note which indices
        // existed (as only indices which were enumerable own properties at this point
        // should be serialized).
        let should_serialize_densely = JSObject::has_fast_elements(array.arrow().arrow().arrow() as *const JSObject)
            && !JSObject::has_holey_elements(array.arrow().arrow().arrow() as *const JSObject);
        if should_serialize_densely {
            Self::write_tag(this, serialization_tag::BEGIN_DENSE_JS_ARRAY);
            Self::write_varint_u32(this, length);
            let mut i: u32 = 0;
            // Fast paths. Note that PACKED_ELEMENTS in particular can bail due to the
            // structure of the elements changing.
            match JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject) {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                        JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                    );
                    i = 0;
                    while i < length {
                        Self::write_smi(
                            this,
                            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            )),
                        );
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
                        cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                            JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                        );
                    i = 0;
                    while i < length {
                        Self::write_tag(this, serialization_tag::DOUBLE);
                        Self::write_double(this, FixedDoubleArray::get_scalar(elements.arrow(), i));
                        i += 1;
                    }
                }
                ElementsKind::PACKED_ELEMENTS => {
                    let old_length = DirectHandle::<Object>::with_object_object(
                        JSArray::length(array.arrow().arrow().arrow()).base,
                        (*this).isolate,
                    );
                    while i < length {
                        if JSArray::length(array.arrow().arrow().arrow()).base.base.ne(old_length.deref_object().base)
                            || !matches!(
                                JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject),
                                ElementsKind::PACKED_ELEMENTS
                            )
                        {
                            // Fall back to slow path.
                            break;
                        }
                        let mut element = DirectHandle::<Object>::with_object_object(
                            <TaggedArrayBase<FixedArray, Object>>::get(
                                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                                    JSObject::elements(array.arrow().arrow().arrow() as *const JSObject),
                                )
                                .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            ),
                            (*this).isolate,
                        );
                        if !Self::write_object(this, element).from_maybe(&false) {
                            return nothing_bool();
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
                    let mut element = DirectHandle::<Object>::new();
                    rt::local!(
                        it = LookupIterator::construct_with_index_and_lookup_start_object(
                            (*this).isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(array),
                            i as usize,
                            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array(array),
                            LookupIteratorConfiguration::OWN
                        )
                    );
                    if !LookupIterator::is_found(it) {
                        // This can happen in the case where an array that was originally dense
                        // became sparse during serialization. It's too late to switch to the
                        // sparse format, but we can mark the elements as absent.
                        Self::write_tag(this, serialization_tag::THE_HOLE);
                        break 'next;
                    }
                    if !Object::get_property(it, false).to_handle_direct_handle(&raw mut element)
                        || !Self::write_object(this, element).from_maybe(&false)
                    {
                        return nothing_bool();
                    }
                }
                i += 1;
            }
            let mut keys = DirectHandle::<FixedArray>::new();
            if !KeyAccumulator::get_keys_isolate(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::KeepNumbers,
                false,
                true,
            )
            .to_handle_direct_handle(&raw mut keys)
            {
                return nothing_bool();
            }
            let mut properties_written: u32 = 0;
            if !Maybe::<u32>::to(
                &Self::write_js_object_properties_slow(
                    this,
                    DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                    keys,
                ),
                &raw mut properties_written,
            ) {
                return nothing_bool();
            }
            Self::write_tag(this, serialization_tag::END_DENSE_JS_ARRAY);
            Self::write_varint_u32(this, properties_written);
            Self::write_varint_u32(this, length);
        } else {
            Self::write_tag(this, serialization_tag::BEGIN_SPARSE_JS_ARRAY);
            Self::write_varint_u32(this, length);
            let mut keys = DirectHandle::<FixedArray>::new();
            let mut properties_written: u32 = 0;
            if !KeyAccumulator::get_keys_isolate(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_array(array),
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::KeepNumbers,
                false,
                false,
            )
            .to_handle_direct_handle(&raw mut keys)
                || !Maybe::<u32>::to(
                    &Self::write_js_object_properties_slow(
                        this,
                        DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                        keys,
                    ),
                    &raw mut properties_written,
                )
            {
                return nothing_bool();
            }
            Self::write_tag(this, serialization_tag::END_SPARSE_JS_ARRAY);
            Self::write_varint_u32(this, properties_written);
            Self::write_varint_u32(this, length);
        }
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_date(this: *mut Self, date: Tagged<JSDate>) {
        Self::write_tag(this, serialization_tag::DATE);
        Self::write_double(this, JSDate::value(date.arrow()));
    }

    pub unsafe fn write_js_primitive_wrapper(this: *mut Self, value: DirectHandle<JSPrimitiveWrapper>) -> Maybe<bool> {
        let inner_value = JSPrimitiveWrapper::value(value.arrow().arrow().arrow()).base;
        if is_true_object(inner_value) {
            Self::write_tag(this, serialization_tag::TRUE_OBJECT);
        } else if is_false_object(inner_value) {
            Self::write_tag(this, serialization_tag::FALSE_OBJECT);
        } else if is_number(inner_value) {
            Self::write_tag(this, serialization_tag::NUMBER_OBJECT);
            Self::write_double(this, Object::number_value_object(inner_value));
        } else if is_bigint(inner_value) {
            Self::write_tag(this, serialization_tag::BIGINT_OBJECT);
            Self::write_bigint_contents(this, cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(inner_value));
        } else if heap_object::is_string(inner_value) {
            Self::write_tag(this, serialization_tag::STRING_OBJECT);
            Self::write_string(
                this,
                direct_handle_tagged::<Tagged<String>, String>(
                    cast::<TaggedObject, Tagged<String>, String, Object>(inner_value),
                    (*this).isolate,
                ),
            );
        } else {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_js_primitive_wrapper(value),
            );
        }
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_regexp(this: *mut Self, regexp: DirectHandle<JSRegExp>) {
        Self::write_tag(this, serialization_tag::REGEXP);
        Self::write_string(
            this,
            direct_handle_tagged::<Tagged<String>, String>(
                JSRegExp::source(regexp.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
                (*this).isolate,
            ),
        );
        Self::write_varint_u32(this, JSRegExp::flags(regexp.arrow().arrow().arrow()).to_u32());
    }

    pub unsafe fn write_js_map(this: *mut Self, js_map: DirectHandle<JSMap>) -> Maybe<bool> {
        // First copy the key-value pairs, since getters could mutate them.
        let table = DirectHandle::<OrderedHashMap>::with_object(
            cast::<TaggedObject, Tagged<OrderedHashMap>, OrderedHashMap, Object>(JSCollection::table(
                js_map.arrow().arrow().arrow() as *const JSCollection,
            )),
            (*this).isolate,
        );
        let length = OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        )
        .wrapping_mul(2);
        let entries = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw_table = table.deref();
        let raw_entries = entries.deref();
        let hash_table_hole = <Tagged<Hole>>::from_tagged_hash_table_hole(
            ReadOnlyRoots::from_isolate((*this).isolate).hash_table_hole_value(),
        );
        let mut result_index: i32 = 0;
        let mut range = OrderedHashTable::<OrderedHashMap, 2>::iterate_entries(
            raw_table.arrow() as *mut OrderedHashTable<OrderedHashMap, 2>
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = OrderedHashTable::<OrderedHashMap, 2>::key_at::<
                    { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                >(raw_table.arrow() as *mut OrderedHashTable<OrderedHashMap, 2>, entry);
                if key.base.eq(hash_table_hole.base.base) {
                    break 'next;
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    raw_entries.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    result_index as u32,
                    key,
                    DEFAULT_MODE,
                );
                result_index = result_index.wrapping_add(1);
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    raw_entries.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    result_index as u32,
                    OrderedHashMap::value_at(raw_table.arrow(), entry),
                    DEFAULT_MODE,
                );
                result_index = result_index.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // Then write it out.
        Self::write_tag(this, serialization_tag::BEGIN_JS_MAP);
        for i in 0..length {
            if !Self::write_object(
                this,
                direct_handle_tagged::<TaggedObject, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        entries.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ),
                    (*this).isolate,
                ),
            )
            .from_maybe(&false)
            {
                return nothing_bool();
            }
        }
        Self::write_tag(this, serialization_tag::END_JS_MAP);
        Self::write_varint_u32(this, length as u32);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_set(this: *mut Self, js_set: DirectHandle<JSSet>) -> Maybe<bool> {
        // First copy the element pointers, since getters could mutate them.
        let table = DirectHandle::<OrderedHashSet>::with_object(
            cast::<TaggedObject, Tagged<OrderedHashSet>, OrderedHashSet, Object>(JSCollection::table(
                js_set.arrow().arrow().arrow() as *const JSCollection,
            )),
            (*this).isolate,
        );
        let length = OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        );
        let entries = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw_table = table.deref();
        let raw_entries = entries.deref();
        let hash_table_hole = <Tagged<Hole>>::from_tagged_hash_table_hole(
            ReadOnlyRoots::from_isolate((*this).isolate).hash_table_hole_value(),
        );
        let mut result_index: i32 = 0;
        let mut range = OrderedHashTable::<OrderedHashSet, 1>::iterate_entries(
            raw_table.arrow() as *mut OrderedHashTable<OrderedHashSet, 1>
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = OrderedHashTable::<OrderedHashSet, 1>::key_at::<
                    { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                >(raw_table.arrow() as *mut OrderedHashTable<OrderedHashSet, 1>, entry);
                if key.base.eq(hash_table_hole.base.base) {
                    break 'next;
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    raw_entries.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    result_index as u32,
                    key,
                    DEFAULT_MODE,
                );
                result_index = result_index.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // Then write it out.
        Self::write_tag(this, serialization_tag::BEGIN_JS_SET);
        for i in 0..length {
            if !Self::write_object(
                this,
                direct_handle_tagged::<TaggedObject, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        entries.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                    ),
                    (*this).isolate,
                ),
            )
            .from_maybe(&false)
            {
                return nothing_bool();
            }
        }
        Self::write_tag(this, serialization_tag::END_JS_SET);
        Self::write_varint_u32(this, length as u32);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_array_buffer(this: *mut Self, array_buffer: DirectHandle<JSArrayBuffer>) -> Maybe<bool> {
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(array_buffer.arrow().arrow().arrow()))
        {
            if (*this).delegate.is_null() {
                return Self::throw_data_clone_error_with_arg0(
                    this,
                    MessageTemplate::DataCloneError,
                    DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
                );
            }
            let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
            let index: Maybe<u32> = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
                .get_shared_array_buffer_id)(
                (*this).delegate,
                v8_isolate,
                rt::same_bytes(Utils::to_local_shared(array_buffer)),
            );
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return nothing_bool();
            }
            Self::write_tag(this, serialization_tag::SHARED_ARRAY_BUFFER);
            Self::write_varint_u32(this, Maybe::<u32>::from_just(&raw const index));
            // SharedArrayBuffers that are actually WebAssembly memories need special
            // handling because they have metadata that may diverge from their
            // BackingStore's.
            //
            // These are handled by also serializing/deserializing their corresponding
            // WebAssembly.Memory object.
            //
            // See comment for WasmMemoryObject::fix_up_resizable_array_buffer for details.
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
            );
            if backing_store.to_bool() && BackingStore::is_wasm_memory(backing_store.arrow()) {
                if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(
                    array_buffer.arrow().arrow().arrow(),
                )) {
                    let memory = Object::get_property_isolate(
                        (*this).isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::<Name>::from_handle_symbol(
                            FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<Isolate>(Isolate::factory(
                                (*this).isolate,
                            )
                                as *mut FactoryBase<Factory>),
                        ),
                    )
                    .to_handle_checked();
                    check!(is_wasm_memory_object(memory.deref_object()), c"IsWasmMemoryObject(*memory)");
                    Self::write_varint_u8(this, wasm_memory_array_buffer_tag::RESIZABLE);
                    if !Self::write_js_receiver(
                        this,
                        DirectHandle::<JSReceiver>::from_handle(cast::<
                            Handle<Object>,
                            Handle<JSReceiver>,
                            JSReceiver,
                            Object,
                        >(memory)),
                    )
                    .from_maybe(&false)
                    {
                        return nothing_bool();
                    }
                } else {
                    Self::write_varint_u8(this, wasm_memory_array_buffer_tag::FIXED_LENGTH);
                    Self::write_varint_usize(this, JSArrayBuffer::byte_length(array_buffer.arrow().arrow().arrow()));
                }
            }
            return Self::throw_if_out_of_memory(this);
        }
        let transfer_entry = IdentityMapZoneAllocationPolicy::<u32>::find(
            &raw const (*this).array_buffer_transfer_map,
            DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
        );
        if !transfer_entry.is_null() {
            Self::write_tag(this, serialization_tag::ARRAY_BUFFER_TRANSFER);
            Self::write_varint_u32(this, *transfer_entry);
            return Self::throw_if_out_of_memory(this);
        }
        if JSArrayBuffer::was_detached(array_buffer.arrow().arrow().arrow()) {
            return Self::throw_data_clone_error(this, MessageTemplate::DataCloneErrorDetachedArrayBuffer);
        }
        let byte_length = JSArrayBuffer::byte_length(array_buffer.arrow().arrow().arrow());
        if byte_length > u32::MAX as usize {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
            );
        }
        let is_resizable = JSArrayBuffer::is_resizable_by_js(array_buffer.arrow().arrow().arrow());
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&raw const is_resizable) {
            Self::write_tag(this, serialization_tag::RESIZABLE_ARRAY_BUFFER);
            Self::write_varint_usize(this, byte_length);
            Self::write_varint_usize(this, JSArrayBuffer::max_byte_length(array_buffer.arrow().arrow().arrow()));
            Self::write_raw_bytes(
                this,
                JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()),
                byte_length,
            );
            return Self::throw_if_out_of_memory(this);
        }
        if JSArrayBuffer::is_immutable(array_buffer.arrow().arrow().arrow()) {
            if matches!((*this).share_immutable_array_buffer, SharedImmutableArrayBufferMode::Enabled)
                && (*V8_FLAGS.p()).js_postmessage_share_immutable_arraybuffer.to_bool()
            {
                rt::scoped!(
                    shared_ptr<BackingStore>,
                    backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
                );
                if backing_store.to_bool() {
                    let it = find_ptr___wrap_iter::<*mut shared_ptr<BackingStore>, shared_ptr<BackingStore>>(
                        VectorBackingStore_2::begin(&raw mut (*this).shared_immutable_backing_stores),
                        VectorBackingStore_2::end(&raw mut (*this).shared_immutable_backing_stores),
                        &raw const backing_store,
                    );
                    let id: u32;
                    if !eq_wrap_iter::<shared_ptr<BackingStore>>(
                        it,
                        VectorBackingStore_2::end(&raw mut (*this).shared_immutable_backing_stores),
                    ) {
                        id = sub_wrap_iter_ptr_ptr___wrap_iter::<shared_ptr<BackingStore>>(
                            it,
                            VectorBackingStore_2::begin(&raw mut (*this).shared_immutable_backing_stores),
                        ) as u32;
                    } else {
                        id = VectorBackingStore_2::size(&raw const (*this).shared_immutable_backing_stores) as u32;
                        VectorBackingStore_2::push_back_7(
                            &raw mut (*this).shared_immutable_backing_stores,
                            &raw const backing_store,
                        );
                    }
                    Self::write_tag(this, serialization_tag::SHARED_IMMUTABLE_ARRAY_BUFFER);
                    Self::write_varint_u32(this, id);
                    return Self::throw_if_out_of_memory(this);
                }
            }
            Self::write_tag(this, serialization_tag::IMMUTABLE_ARRAY_BUFFER);
        } else {
            Self::write_tag(this, serialization_tag::ARRAY_BUFFER);
        }
        Self::write_varint_usize(this, byte_length);
        Self::write_raw_bytes(this, JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()), byte_length);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_array_buffer_view(this: *mut Self, view: Tagged<JSArrayBufferView>) -> Maybe<bool> {
        if (*this).treat_array_buffer_views_as_host_objects {
            return Self::write_host_object(
                this,
                DirectHandle::<JSObject>::from_direct_handle_js_array_buffer_view(direct_handle_tagged::<
                    Tagged<JSArrayBufferView>,
                    JSArrayBufferView,
                >(
                    view, (*this).isolate
                )),
            );
        }
        Self::write_tag(this, serialization_tag::ARRAY_BUFFER_VIEW);
        let mut tag = array_buffer_view_tag::INT8_ARRAY;
        if is_js_typed_array_heap_object(view.base) {
            if JSTypedArray::is_out_of_bounds(
                cast::<Tagged<JSArrayBufferView>, Tagged<JSTypedArray>, JSTypedArray, JSArrayBufferView>(view).arrow(),
            ) {
                return Self::throw_data_clone_error_with_arg0(
                    this,
                    MessageTemplate::DataCloneError,
                    DirectHandle::<Object>::from_direct_handle_js_array_buffer_view(direct_handle_tagged::<
                        Tagged<JSArrayBufferView>,
                        JSArrayBufferView,
                    >(
                        view, (*this).isolate
                    )),
                );
            }
            match JSTypedArray::type_(
                cast::<Tagged<JSArrayBufferView>, Tagged<JSTypedArray>, JSTypedArray, JSArrayBufferView>(view).arrow(),
            ) {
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
            if is_js_rab_gsab_data_view_heap_object(view.base)
                && JSRabGsabDataView::is_out_of_bounds(
                    cast::<Tagged<JSArrayBufferView>, Tagged<JSRabGsabDataView>, JSRabGsabDataView, JSArrayBufferView>(
                        view,
                    )
                    .arrow(),
                )
            {
                return Self::throw_data_clone_error_with_arg0(
                    this,
                    MessageTemplate::DataCloneError,
                    DirectHandle::<Object>::from_direct_handle_js_array_buffer_view(direct_handle_tagged::<
                        Tagged<JSArrayBufferView>,
                        JSArrayBufferView,
                    >(
                        view, (*this).isolate
                    )),
                );
            }
            tag = array_buffer_view_tag::DATA_VIEW;
        }
        Self::write_varint_u8(this, tag);
        Self::write_varint_usize(this, JSArrayBufferView::byte_offset(view.arrow()));
        Self::write_varint_usize(this, JSArrayBufferView::byte_length(view.arrow()));
        let flags =
            BitFieldBool0U32::encode_bool::<{ BIT_FIELD_SHIFT_0 }>(JSArrayBufferView::is_length_tracking(view.arrow()))
                | BitFieldBool1U32::encode_bool::<{ BIT_FIELD_SHIFT_1 }>(JSArrayBufferView::is_backed_by_rab(
                    view.arrow(),
                ));
        Self::write_varint_u32(this, flags);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_js_error(this: *mut Self, error: DirectHandle<JSObject>) -> Maybe<bool> {
        let mut stack = DirectHandle::<Object>::new();
        let mut message_desc = PropertyDescriptor::new();
        let message_found = JSReceiver::get_own_property_descriptor_isolate(
            (*this).isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(error),
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::message_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut message_desc,
        );
        maybe_return!(message_found, nothing_bool());
        let mut cause_desc = PropertyDescriptor::new();
        let cause_found = JSReceiver::get_own_property_descriptor_isolate(
            (*this).isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(error),
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::cause_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut cause_desc,
        );
        Self::write_tag(this, serialization_tag::ERROR);
        let mut name_object = DirectHandle::<Object>::new();
        if !JSReceiver::get_property_str(
            (*this).isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(error),
            c"name".as_ptr(),
        )
        .to_handle_direct_handle(&raw mut name_object)
        {
            return nothing_bool();
        }
        let mut name = DirectHandle::<String>::new();
        if !Object::to_string_object_direct_handle((*this).isolate, name_object).to_handle(&raw mut name) {
            return nothing_bool();
        }
        if String::is_one_byte_equal_to(
            name.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"EvalError".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::write_varint_u8(this, error_tag::EVAL_ERROR_PROTOTYPE);
        } else if String::is_one_byte_equal_to(
            name.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"RangeError".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::write_varint_u8(this, error_tag::RANGE_ERROR_PROTOTYPE);
        } else if String::is_one_byte_equal_to(
            name.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ReferenceError".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::write_varint_u8(this, error_tag::REFERENCE_ERROR_PROTOTYPE);
        } else if String::is_one_byte_equal_to(
            name.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"SyntaxError".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::write_varint_u8(this, error_tag::SYNTAX_ERROR_PROTOTYPE);
        } else if String::is_one_byte_equal_to(
            name.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"TypeError".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::write_varint_u8(this, error_tag::TYPE_ERROR_PROTOTYPE);
        } else if String::is_one_byte_equal_to(
            name.arrow().arrow().arrow(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"URIError".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::write_varint_u8(this, error_tag::URI_ERROR_PROTOTYPE);
        } else {
            // The default prototype in the deserialization side is Error.prototype, so
            // we don't have to do anything here.
        }
        if Maybe::<bool>::from_just(&raw const message_found)
            && PropertyDescriptor::is_data_descriptor(&raw mut message_desc)
        {
            let mut message = DirectHandle::<String>::new();
            if !Object::to_string_js_any_handle((*this).isolate, PropertyDescriptor::value(&raw const message_desc))
                .to_handle_direct_handle(&raw mut message)
            {
                return nothing_bool();
            }
            Self::write_varint_u8(this, error_tag::MESSAGE);
            Self::write_string(this, message);
        }
        if !Object::get_property_isolate(
            (*this).isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(error),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::stack_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to_handle_direct_handle(&raw mut stack)
        {
            return nothing_bool();
        }
        if heap_object::is_string(stack.deref_object()) {
            Self::write_varint_u8(this, error_tag::STACK);
            Self::write_string(this, cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(stack));
        }
        // The {cause} can self-reference the error. We add at the end, so that we can
        // create the Error first when deserializing.
        if Maybe::<bool>::from_just(&raw const cause_found)
            && PropertyDescriptor::is_data_descriptor(&raw mut cause_desc)
        {
            let cause = DirectHandle::<Object>::from_handle_js_any(PropertyDescriptor::value(&raw const cause_desc));
            Self::write_varint_u8(this, error_tag::CAUSE);
            if !Self::write_object(this, cause).from_maybe(&false) {
                return nothing_bool();
            }
        }
        Self::write_varint_u8(this, error_tag::END);
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_wasm_module(this: *mut Self, object: DirectHandle<WasmModuleObject>) -> Maybe<bool> {
        if (*this).delegate.is_null() {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_wasm_module_object(object),
            );
        }
        let transfer_id: Maybe<u32> = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
            .get_wasm_module_transfer_id)(
            (*this).delegate,
            (*this).isolate as *mut v8_isolate::Isolate,
            rt::same_bytes(Utils::to_local_wasm_module_object(object)),
        );
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        let mut id: u32 = 0;
        if Maybe::<u32>::to(&raw const transfer_id, &raw mut id) {
            Self::write_tag(this, serialization_tag::WASM_MODULE_TRANSFER);
            Self::write_varint_u32(this, id);
            return just_move::<bool>(true);
        }
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_wasm_memory(this: *mut Self, object: DirectHandle<WasmMemoryObject>) -> Maybe<bool> {
        let shared_ab = WasmMemoryObject::get_array_buffer((*this).isolate, object);
        if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(shared_ab.arrow().arrow().arrow())) {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_wasm_memory_object(object),
            );
        }
        Self::write_tag(this, serialization_tag::WASM_MEMORY_TRANSFER);
        Self::write_zig_zag(this, WasmMemoryObject::maximum_pages(object.arrow().arrow().arrow()));
        Self::write_byte(
            this,
            if WasmMemoryObject::is_memory64(object.arrow().arrow().arrow()) { 1i32 } else { 0i32 } as u8,
        );
        Self::write_js_receiver(this, DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(shared_ab))
    }

    pub unsafe fn write_shared_object(this: *mut Self, object: DirectHandle<HeapObject>) -> Maybe<bool> {
        if (*this).delegate.is_null() || !Isolate::has_shared_space((*this).isolate) {
            return Self::throw_data_clone_error_with_arg0(
                this,
                MessageTemplate::DataCloneError,
                DirectHandle::<Object>::from_direct_handle_heap_object(object),
            );
        }
        // The first time a shared object is serialized, a new conveyor is made. This
        // conveyor is used for every shared object in this serialization and
        // subsequent deserialization sessions. The embedder owns the lifetime of the
        // conveyor.
        if (*this).shared_object_conveyor.is_null() {
            let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
            rt::object!(v8_conveyor = SharedValueConveyor::construct(v8_isolate));
            (*this).shared_object_conveyor = (*v8_conveyor).private.get();
            if !((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).adopt_shared_value_conveyor)(
                (*this).delegate,
                v8_isolate,
                v8_conveyor,
            ) {
                (*this).shared_object_conveyor = std::ptr::null_mut::<SharedObjectConveyorHandles>();
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return nothing_bool();
                }
                return nothing_bool();
            }
        }
        Self::write_tag(this, serialization_tag::SHARED_OBJECT);
        Self::write_varint_u32(
            this,
            SharedObjectConveyorHandles::persist((*this).shared_object_conveyor, object.deref_heap_object()),
        );
        Self::throw_if_out_of_memory(this)
    }

    pub unsafe fn write_host_object(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        Self::write_tag(this, serialization_tag::HOST_OBJECT);
        if (*this).delegate.is_null() {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function::<DirectHandle<JSObject>, JSObject>(
                        Isolate::factory((*this).isolate),
                        DirectHandle::<JSFunction>::from_handle(Isolate::error_function((*this).isolate)),
                        MessageTemplate::DataCloneError,
                        object,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return nothing_bool();
        }
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        ((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).write_host_object)(
            (*this).delegate,
            v8_isolate,
            rt::same_bytes(Utils::to_local_js_object(object)),
        );
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        Self::throw_if_out_of_memory(this)
    }

    /// Reads the specified keys from the object and writes key-value pairs to the
    /// buffer. Returns the number of keys actually written, which may be smaller
    /// if some keys are not own properties when accessed.
    pub unsafe fn write_js_object_properties_slow(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        keys: DirectHandle<FixedArray>,
    ) -> Maybe<u32> {
        let mut properties_written: u32 = 0;
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..length {
            let key = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                (*this).isolate,
            );
            rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>((*this).isolate, key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    (*this).isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                    *lookup_key,
                    LookupIteratorConfiguration::OWN
                )
            );
            let mut value = DirectHandle::<Object>::new();
            if !Object::get_property(it, false).to_handle_direct_handle(&raw mut value) {
                return nothing_6();
            }
            // If the property is no longer found, do not serialize it.
            // This could happen if a getter deleted the property.
            if !LookupIterator::is_found(it) {
                continue;
            }
            if !Self::write_object(this, key).from_maybe(&false) || !Self::write_object(this, value).from_maybe(&false)
            {
                return nothing_6();
            }
            properties_written = properties_written.wrapping_add(1);
        }
        just::<u32>(properties_written)
    }

    pub unsafe fn is_host_object(this: *mut Self, js_object: DirectHandle<JSObject>) -> Maybe<bool> {
        if !(*this).has_custom_host_objects {
            return just_move::<bool>(
                JSObject::get_embedder_field_count_with_map(HeapObject::map(
                    js_object.arrow().arrow().arrow() as *const HeapObject
                )) != 0,
            );
        }
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        let result: Maybe<bool> = ((**((*this).delegate as *const *const ValueSerializerDelegateVtable))
            .is_host_object)(
            (*this).delegate, v8_isolate, rt::same_bytes(Utils::to_local_js_object(js_object))
        );
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        if (*this).out_of_memory {
            return Self::throw_if_out_of_memory(this);
        }
        result
    }

    pub unsafe fn throw_if_out_of_memory(this: *mut Self) -> Maybe<bool> {
        if (*this).out_of_memory {
            return Self::throw_data_clone_error(this, MessageTemplate::DataCloneErrorOutOfMemory);
        }
        just_move::<bool>(true)
    }

    /// Asks the delegate to handle an error that occurred during data cloning, by
    /// throwing an exception appropriate for the host.
    #[inline(never)]
    pub unsafe fn throw_data_clone_error(this: *mut Self, template_index: MessageTemplate) -> Maybe<bool> {
        Self::throw_data_clone_error_with_arg0(this, template_index, DirectHandle::<Object>::new())
    }

    #[inline(never)]
    pub unsafe fn throw_data_clone_error_with_arg0(
        this: *mut Self,
        index: MessageTemplate,
        arg0: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let message: DirectHandle<String> = {
            let mut t = rt::room!([DirectHandle<Object>; 1]);
            MessageFormatter::format(
                (*this).isolate,
                index,
                if arg0.is_null() {
                    ConstVector::<DirectHandle<Object>>::new()
                } else {
                    t = [arg0];
                    vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                        __begin: &raw const t as *const DirectHandle<Object>,
                        __size: 1,
                    })
                },
            )
        };
        if !(*this).delegate.is_null() {
            ((**((*this).delegate as *const *const ValueSerializerDelegateVtable)).throw_data_clone_error)(
                (*this).delegate,
                rt::same_bytes(Utils::to_local_string(message)),
            );
        } else {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function_string_2(
                        Isolate::factory((*this).isolate),
                        DirectHandle::<JSFunction>::from_handle(Isolate::error_function((*this).isolate)),
                        message,
                        DirectHandle::<Object>::new(),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        nothing_bool()
    }
}

impl ValueDeserializer {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        data: ConstVector<u8>,
        delegate: *mut ValueDeserializerDelegate,
    ) {
        (*this).isolate = isolate;
        (*this).delegate = delegate;
        (*this).position = data.begin();
        (*this).end = data.end();
        (*this).version = 0;
        (*this).next_id = 0;
        (*this).version_13_broken_data_mode = false;
        (*this).suppress_deserialization_errors = false;
        (*this).id_map = Handle::<FixedArray>::from_handle::<ReadOnly<FixedArray>>(GlobalHandles::create_fixed_array(
            Isolate::global_handles(isolate),
            ReadOnlyRoots::from_isolate((*this).isolate).empty_fixed_array(),
        ));
        (*this).array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::new();
        (*this).shared_object_conveyor = std::ptr::null::<SharedObjectConveyorHandles>();
        (*this).shared_immutable_backing_stores = VectorBackingStore_2::new();
    }

    pub unsafe fn construct_str(this: *mut Self, isolate: *mut Isolate, data: *const u8, size: usize) {
        (*this).isolate = isolate;
        (*this).delegate = std::ptr::null_mut::<ValueDeserializerDelegate>();
        (*this).position = data;
        (*this).end = data.add(size);
        (*this).version = 0;
        (*this).next_id = 0;
        (*this).version_13_broken_data_mode = false;
        (*this).suppress_deserialization_errors = false;
        (*this).id_map = Handle::<FixedArray>::from_handle::<ReadOnly<FixedArray>>(GlobalHandles::create_fixed_array(
            Isolate::global_handles(isolate),
            ReadOnlyRoots::from_isolate((*this).isolate).empty_fixed_array(),
        ));
        (*this).array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::new();
        (*this).shared_object_conveyor = std::ptr::null::<SharedObjectConveyorHandles>();
        (*this).shared_immutable_backing_stores = VectorBackingStore_2::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        GlobalHandles::destroy_with_location((*this).id_map.base.location());
        let mut transfer_map_handle = Handle::<Object>::new();
        if (*this).array_buffer_transfer_map.to_handle_2::<Object>(&raw mut transfer_map_handle) {
            GlobalHandles::destroy_with_location(transfer_map_handle.base.location());
        }
        VectorBackingStore_2::destroy_2(&raw mut (*this).shared_immutable_backing_stores);
    }

    /// Runs version detection logic, which may fail if the format is invalid.
    pub unsafe fn read_header(this: *mut Self) -> Maybe<bool> {
        if (*this).position < (*this).end && *(*this).position == serialization_tag::VERSION {
            Maybe::<u8>::to_checked(&Self::read_tag(this));
            if !Maybe::<u32>::to(&Self::read_varint_loop_u32(this), &raw mut (*this).version)
                || (*this).version > LATEST_VERSION
            {
                Isolate::throw(
                    (*this).isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error(
                            Isolate::factory((*this).isolate),
                            MessageTemplate::DataCloneDeserializationVersionError,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return nothing_bool();
            }
        }
        just_move::<bool>(true)
    }

    /// Reading the wire format.
    pub unsafe fn peek_tag(this: *const Self) -> Maybe<u8> {
        let mut peek_position = (*this).position;
        let mut tag: SerializationTag = 0;
        loop {
            if peek_position >= (*this).end {
                return nothing_5();
            }
            tag = *peek_position;
            peek_position = peek_position.add(1);
            if tag != serialization_tag::PADDING {
                break;
            }
        }
        just::<SerializationTag>(tag)
    }

    pub unsafe fn consume_tag(this: *mut Self, peeked_tag: SerializationTag) {
        Maybe::<u8>::to_checked(&Self::read_tag(this));
    }

    pub unsafe fn read_tag(this: *mut Self) -> Maybe<u8> {
        let mut tag: SerializationTag = 0;
        loop {
            if (*this).position >= (*this).end {
                return nothing_5();
            }
            tag = *(*this).position;
            (*this).position = (*this).position.add(1);
            if tag != serialization_tag::PADDING {
                break;
            }
        }
        just::<SerializationTag>(tag)
    }

    #[inline(always)]
    pub unsafe fn read_varint_u8(this: *mut Self) -> Maybe<u8> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<u8>() > 4 {
            return Self::read_varint_loop_u8(this);
        }
        let max_read_position = (*this).position.add(size_of::<u8>()).add(1);
        if max_read_position >= (*this).end {
            return Self::read_varint_loop_u8(this);
        }
        let mut value: u8 = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than read_varint_loop.
        if 0 < size_of::<u8>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= byte;
                return just::<u8>(value);
            } else {
                value |= byte & 0x7F;
            }
        }
        if 7 < size_of::<u8>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= byte << 7;
                return just::<u8>(value);
            } else {
                value |= (byte & 0x7F) << 7;
            }
        }
        if 14 < size_of::<u8>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 14) as u8;
                return just::<u8>(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 14) as u8;
            }
        }
        if 21 < size_of::<u8>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 21) as u8;
                return just::<u8>(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 21) as u8;
            }
        }
        if 28 < size_of::<u8>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 28) as u8;
                return just::<u8>(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 28) as u8;
            }
        }
        just::<u8>(value)
    }

    #[inline(always)]
    pub unsafe fn read_varint_u32(this: *mut Self) -> Maybe<u32> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<u32>() > 4 {
            return Self::read_varint_loop_u32(this);
        }
        let max_read_position = (*this).position.add(size_of::<u32>()).add(1);
        if max_read_position >= (*this).end {
            return Self::read_varint_loop_u32(this);
        }
        let mut value: u32 = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than read_varint_loop.
        if 0 < size_of::<u32>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= byte as u32;
                return just::<u32>(value);
            } else {
                value |= (byte & 0x7F) as u32;
            }
        }
        if 7 < size_of::<u32>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 7;
                return just::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 7;
            }
        }
        if 14 < size_of::<u32>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 14;
                return just::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 14;
            }
        }
        if 21 < size_of::<u32>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 21;
                return just::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 21;
            }
        }
        if 28 < size_of::<u32>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 28;
                return just::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 28;
            }
        }
        just::<u32>(value)
    }

    #[inline(always)]
    pub unsafe fn read_varint_usize(this: *mut Self) -> Maybe<usize> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<usize>() > 4 {
            return Self::read_varint_loop_usize(this);
        }
        let max_read_position = (*this).position.add(size_of::<usize>()).add(1);
        if max_read_position >= (*this).end {
            return Self::read_varint_loop_usize(this);
        }
        let mut value: usize = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than read_varint_loop.
        if 0 < size_of::<usize>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= byte as usize;
                return just::<usize>(value);
            } else {
                value |= (byte & 0x7F) as usize;
            }
        }
        if 7 < size_of::<usize>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 7;
                return just::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 7;
            }
        }
        if 14 < size_of::<usize>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 14;
                return just::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 14;
            }
        }
        if 21 < size_of::<usize>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 21;
                return just::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 21;
            }
        }
        if 28 < size_of::<usize>() * 8 {
            let byte = *(*this).position;
            (*this).position = (*this).position.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 28;
                return just::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 28;
            }
        }
        just::<usize>(value)
    }

    #[inline(never)]
    pub unsafe fn read_varint_loop_u8(this: *mut Self) -> Maybe<u8> {
        let mut value: u8 = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if (*this).position >= (*this).end {
                return nothing_5();
            }
            let byte = *(*this).position;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<u8>() * 8 {
                value |= (((byte & 0x7F) as i32) << shift) as u8;
                shift += 7;
            } else {
                return just::<u8>(value);
            }
            (*this).position = (*this).position.add(1);
            if !has_another_byte {
                break;
            }
        }
        just::<u8>(value)
    }

    #[inline(never)]
    pub unsafe fn read_varint_loop_u32(this: *mut Self) -> Maybe<u32> {
        let mut value: u32 = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if (*this).position >= (*this).end {
                return nothing_6();
            }
            let byte = *(*this).position;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<u32>() * 8 {
                value |= ((byte & 0x7F) as u32) << shift;
                shift += 7;
            } else {
                return just::<u32>(value);
            }
            (*this).position = (*this).position.add(1);
            if !has_another_byte {
                break;
            }
        }
        just::<u32>(value)
    }

    #[inline(never)]
    pub unsafe fn read_varint_loop_usize(this: *mut Self) -> Maybe<usize> {
        let mut value: usize = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if (*this).position >= (*this).end {
                return nothing_2();
            }
            let byte = *(*this).position;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<usize>() * 8 {
                value |= ((byte & 0x7F) as usize) << shift;
                shift += 7;
            } else {
                return just::<usize>(value);
            }
            (*this).position = (*this).position.add(1);
            if !has_another_byte {
                break;
            }
        }
        just::<usize>(value)
    }

    pub unsafe fn read_zig_zag(this: *mut Self) -> Maybe<i32> {
        // Writes a signed integer as a varint using ZigZag encoding (i.e. 0 is
        // encoded as 0, -1 as 1, 1 as 2, -2 as 3, and so on).
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        let mut unsigned_value: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut unsigned_value) {
            return nothing_i32();
        }
        just_move::<i32>((unsigned_value >> 1) as i32 ^ -((unsigned_value & 1) as i32))
    }

    pub unsafe fn read_double(this: *mut Self) -> Maybe<f64> {
        // Warning: this uses host endianness.
        if size_of::<f64>() > rt::ptr_diff((*this).end, (*this).position) as u32 as usize {
            return nothing_f64();
        }
        let mut value: f64 = ((*this).position as *const f64).read_unaligned();
        (*this).position = (*this).position.add(size_of::<f64>());
        if isnan_f64(value) {
            value = f64::NAN;
        }
        just::<f64>(value)
    }

    pub unsafe fn read_raw_bytes(this: *mut Self, size: usize) -> Maybe<ConstVector<u8>> {
        if size > rt::ptr_diff((*this).end, (*this).position) as usize {
            return nothing::<ConstVector<u8>>();
        }
        let start = (*this).position;
        (*this).position = (*this).position.add(size);
        just_move::<ConstVector<u8>>(ConstVector::<u8>::with_data(start, size))
    }

    pub unsafe fn read_raw_two_bytes(this: *mut Self, size: usize) -> Maybe<ConstVector<u16>> {
        if !is_aligned_usize_i32((*this).position as usize, 2)
            || size > rt::ptr_diff((*this).end, (*this).position) as usize
            || size % size_of::<u16>() != 0
        {
            return nothing::<ConstVector<u16>>();
        }
        let start = (*this).position as *const u16;
        (*this).position = (*this).position.add(size);
        just_move::<ConstVector<u16>>(ConstVector::<u16>::with_data(start, size / size_of::<u16>()))
    }

    pub unsafe fn read_byte(this: *mut Self, value: *mut u8) -> bool {
        if (rt::ptr_diff((*this).end, (*this).position) as usize) < size_of::<u8>() {
            return false;
        }
        *value = *(*this).position;
        (*this).position = (*this).position.add(1);
        true
    }

    /// Publicly exposed wire format writing methods.
    /// These are intended for use within the delegate's write_host_object method.
    pub unsafe fn read_uint32(this: *mut Self, value: *mut u32) -> bool {
        Maybe::<u32>::to(&Self::read_varint_u32(this), value)
    }

    pub unsafe fn read_uint64(this: *mut Self, value: *mut usize) -> bool {
        Maybe::<usize>::to(&Self::read_varint_usize(this), value)
    }

    /// Read value as uint64_t and check that it fits into size_t.
    pub unsafe fn read_size_t(this: *mut Self, value: *mut usize) -> bool {
        let mut value64: usize = 0;
        if !Maybe::<usize>::to(&Self::read_varint_usize(this), &raw mut value64) || value64 > usize::MAX {
            return false;
        }
        *value = value64;
        true
    }

    pub unsafe fn read_double_with_value(this: *mut Self, value: *mut f64) -> bool {
        Maybe::<f64>::to(&Self::read_double(this), value)
    }

    pub unsafe fn read_raw_bytes_with_data(this: *mut Self, length: usize, data: *mut *const rt::c_void) -> bool {
        if length > rt::ptr_diff((*this).end, (*this).position) as usize {
            return false;
        }
        *data = (*this).position as *const rt::c_void;
        (*this).position = (*this).position.add(length);
        true
    }

    /// Accepts the array buffer corresponding to the one passed previously to
    /// ValueSerializer::transfer_array_buffer.
    pub unsafe fn transfer_array_buffer(this: *mut Self, transfer_id: u32, array_buffer: DirectHandle<JSArrayBuffer>) {
        if (*this).array_buffer_transfer_map.base.is_null() {
            (*this).array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::from_handle::<
                SimpleNumberDictionary,
            >(GlobalHandles::create::<SimpleNumberDictionary>(
                Isolate::global_handles((*this).isolate),
                HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::make(
                    (*this).isolate,
                    0,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
                .deref(),
            ));
        }
        let dictionary = (*this).array_buffer_transfer_map.to_handle_checked();
        let new_dictionary = DirectHandle::<SimpleNumberDictionary>::from_handle(SimpleNumberDictionary::set(
            (*this).isolate,
            dictionary,
            transfer_id,
            DirectHandle::<Object>::from_direct_handle_js_array_buffer(array_buffer),
        ));
        if !new_dictionary.is_identical_to::<SimpleNumberDictionary>(dictionary) {
            GlobalHandles::destroy_with_location(dictionary.base.location());
            (*this).array_buffer_transfer_map = MaybeHandle::<SimpleNumberDictionary>::from_handle::<
                SimpleNumberDictionary,
            >(GlobalHandles::create::<SimpleNumberDictionary>(
                Isolate::global_handles((*this).isolate),
                new_dictionary.deref(),
            ));
        }
    }

    /// Deserializes a V8 object from the buffer.
    pub unsafe fn read_object_wrapper(this: *mut Self) -> MaybeDirectHandle<Object> {
        // We had a bug which produced invalid version 13 data (see
        // crbug.com/1284506). This compatibility mode tries to first read the data
        // normally, and if it fails, and the version is 13, tries to read the broken
        // format.
        let original_position = (*this).position;
        (*this).suppress_deserialization_errors = true;
        let mut result = Self::read_object(this);
        // The deserialization code doesn't throw errors for invalid data. It throws
        // errors for stack overflows, though, and in that case we won't retry.
        if result.is_null() && (*this).version == 13 && !Isolate::has_exception((*this).isolate) {
            (*this).version_13_broken_data_mode = true;
            (*this).position = original_position;
            result = Self::read_object(this);
        }
        if result.is_null() && !Isolate::has_exception((*this).isolate) {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        result
    }

    pub unsafe fn read_object(this: *mut Self) -> MaybeDirectHandle<Object> {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate((*this).isolate));
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, MaybeDirectHandle::<Object>::new());
        let mut result = Self::read_object_internal(this);
        // ArrayBufferView is special in that it consumes the value before it, even
        // after format version 0.
        let mut object = DirectHandle::<Object>::new();
        let mut tag: SerializationTag = 0;
        if result.to_handle(&raw mut object)
            && is_js_array_buffer(object.deref_object())
            && Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag)
            && tag == serialization_tag::ARRAY_BUFFER_VIEW
        {
            Self::consume_tag(this, serialization_tag::ARRAY_BUFFER_VIEW);
            result = MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArrayBufferView>(
                Self::read_js_array_buffer_view(
                    this,
                    cast::<DirectHandle<Object>, DirectHandle<JSArrayBuffer>, JSArrayBuffer, Object>(object),
                ),
            );
        }
        if result.is_null() && !(*this).suppress_deserialization_errors && !Isolate::has_exception((*this).isolate) {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        result
    }

    /// Like ReadObject, but skips logic for special cases in simulating the
    /// "stack machine".
    pub unsafe fn read_object_internal(this: *mut Self) -> MaybeDirectHandle<Object> {
        let mut tag: SerializationTag = 0;
        if !Maybe::<u8>::to(&Self::read_tag(this), &raw mut tag) {
            return MaybeDirectHandle::new();
        }
        let on = tag;
        match on {
            serialization_tag::VERIFY_OBJECT_COUNT => {
                // Read the count and ignore it.
                if Self::read_varint_u32(this).is_nothing() {
                    return MaybeDirectHandle::new();
                }
                Self::read_object(this)
            }
            serialization_tag::UNDEFINED => MaybeDirectHandle::<Object>::from_handle::<Undefined>(
                FactoryBase::<Factory>::undefined_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
            ),
            serialization_tag::NULL => MaybeDirectHandle::<Object>::from_handle::<Null>(
                FactoryBase::<Factory>::null_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
            ),
            serialization_tag::TRUE => MaybeDirectHandle::<Object>::from_handle::<True>(
                FactoryBase::<Factory>::true_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
            ),
            serialization_tag::FALSE => MaybeDirectHandle::<Object>::from_handle::<False>(
                FactoryBase::<Factory>::false_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
            ),
            serialization_tag::INT32 => {
                let number = Self::read_zig_zag(this);
                if number.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        Maybe::<i32>::from_just(&raw const number),
                    ),
                )
            }
            serialization_tag::UINT32 => {
                let number = Self::read_varint_u32(this);
                if number.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_uint::<Isolate, { AllocationType::Young as u8 }>(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        Maybe::<u32>::from_just(&raw const number),
                    ),
                )
            }
            serialization_tag::DOUBLE => {
                let number = Self::read_double(this);
                if number.is_nothing() {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        Maybe::<f64>::from_just(&raw const number),
                    ),
                )
            }
            serialization_tag::BIGINT => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<BigInt>(Self::read_bigint(this))
            }
            serialization_tag::UTF8_STRING => MaybeDirectHandle::<Object>::from_maybe_direct_handle::<String>(
                Self::read_utf8_string(this, AllocationType::Young),
            ),
            serialization_tag::ONE_BYTE_STRING => MaybeDirectHandle::<Object>::from_maybe_direct_handle::<String>(
                Self::read_one_byte_string(this, AllocationType::Young),
            ),
            serialization_tag::TWO_BYTE_STRING => MaybeDirectHandle::<Object>::from_maybe_direct_handle::<String>(
                Self::read_two_byte_string(this, AllocationType::Young),
            ),
            serialization_tag::OBJECT_REFERENCE => {
                let mut id: u32 = 0;
                if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut id) {
                    return MaybeDirectHandle::new();
                }
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSReceiver>(Self::get_object_with_id(this, id))
            }
            serialization_tag::BEGIN_JS_OBJECT => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSObject>(Self::read_js_object(this))
            }
            serialization_tag::BEGIN_SPARSE_JS_ARRAY => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArray>(Self::read_sparse_js_array(this))
            }
            serialization_tag::BEGIN_DENSE_JS_ARRAY => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArray>(Self::read_dense_js_array(this))
            }
            serialization_tag::DATE => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSDate>(Self::read_js_date(this))
            }
            serialization_tag::TRUE_OBJECT
            | serialization_tag::FALSE_OBJECT
            | serialization_tag::NUMBER_OBJECT
            | serialization_tag::BIGINT_OBJECT
            | serialization_tag::STRING_OBJECT => MaybeDirectHandle::<Object>::from_maybe_direct_handle::<
                JSPrimitiveWrapper,
            >(Self::read_js_primitive_wrapper(this, tag)),
            serialization_tag::REGEXP => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSRegExp>(Self::read_js_regexp(this))
            }
            serialization_tag::BEGIN_JS_MAP => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSMap>(Self::read_js_map(this))
            }
            serialization_tag::BEGIN_JS_SET => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSSet>(Self::read_js_set(this))
            }
            serialization_tag::ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArrayBuffer>(Self::read_js_array_buffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    StrongAlias::<ResizableFlagTag, bool>::from_move(false),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::RESIZABLE_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArrayBuffer>(Self::read_js_array_buffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    StrongAlias::<ResizableFlagTag, bool>::from_move(true),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::IMMUTABLE_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArrayBuffer>(Self::read_js_array_buffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    StrongAlias::<ResizableFlagTag, bool>::from_move(false),
                    /* is_immutable */ true,
                ))
            }
            serialization_tag::SHARED_IMMUTABLE_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArrayBuffer>(
                    Self::read_shared_immutable_js_array_buffer(this),
                )
            }
            serialization_tag::ARRAY_BUFFER_TRANSFER => MaybeDirectHandle::<Object>::from_maybe_direct_handle::<
                JSArrayBuffer,
            >(Self::read_transferred_js_array_buffer(this)),
            serialization_tag::SHARED_ARRAY_BUFFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSArrayBuffer>(Self::read_js_array_buffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::from_move(true),
                    StrongAlias::<ResizableFlagTag, bool>::from_move(false),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::ERROR => Self::read_js_error(this),
            serialization_tag::WASM_MODULE_TRANSFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSObject>(Self::read_wasm_module_transfer(this))
            }
            serialization_tag::WASM_MEMORY_TRANSFER => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<WasmMemoryObject>(Self::read_wasm_memory(this))
            }
            serialization_tag::HOST_OBJECT => {
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<JSObject>(Self::read_host_object(this))
            }
            _ => {
                if on == serialization_tag::SHARED_OBJECT {
                    if (*this).version >= 15 {
                        return MaybeDirectHandle::from_maybe_direct_handle::<HeapObject>(Self::read_shared_object(
                            this,
                        ));
                    }
                }
                // Before there was an explicit tag for host objects, all unknown tags
                // were delegated to the host.
                if (*this).version < 13 {
                    (*this).position = (*this).position.sub(1);
                    return MaybeDirectHandle::from_maybe_direct_handle::<JSObject>(Self::read_host_object(this));
                }
                MaybeDirectHandle::<Object>::new()
            }
        }
    }

    /// Reads a string intended to be part of a more complicated object.
    /// Before v12, these are UTF-8 strings. After, they can be any encoding
    /// permissible for a string (with the relevant tag).
    pub unsafe fn read_string(this: *mut Self) -> MaybeDirectHandle<String> {
        if (*this).version < 12 {
            return Self::read_utf8_string(this, AllocationType::Young);
        }
        let mut object = DirectHandle::<Object>::new();
        if !Self::read_object(this).to_handle(&raw mut object) || !heap_object::is_string(object.deref_object()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(
            object,
        ))
    }

    /// Reading V8 objects of specific kinds.
    /// The tag is assumed to have already been read.
    pub unsafe fn read_bigint(this: *mut Self) -> MaybeDirectHandle<BigInt> {
        let mut bitfield: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut bitfield) {
            return MaybeDirectHandle::new();
        }
        let bytelength = BigInt::digits_byte_length_for_bitfield(bitfield);
        let mut digits_storage = ConstVector::<u8>::new();
        if !Maybe::<ConstVector<u8>>::to_ptr_2(&Self::read_raw_bytes(this, bytelength), &raw mut digits_storage) {
            return MaybeDirectHandle::new();
        }
        BigInt::from_serialized_digits((*this).isolate, bitfield, digits_storage)
    }

    pub unsafe fn read_utf8_string(this: *mut Self, allocation: AllocationType) -> MaybeDirectHandle<String> {
        let mut utf8_length: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut utf8_length) {
            return MaybeDirectHandle::new();
        }
        // utf8_length is checked in read_raw_bytes.
        let mut utf8_bytes = ConstVector::<u8>::new();
        if !Maybe::<ConstVector<u8>>::to_ptr_2(&Self::read_raw_bytes(this, utf8_length as usize), &raw mut utf8_bytes) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_maybe_handle(Factory::new_string_from_utf8_u8(
            Isolate::factory((*this).isolate),
            utf8_bytes,
            Utf8Variant::LossyUtf8,
            allocation,
        ))
    }

    pub unsafe fn read_one_byte_string(this: *mut Self, allocation: AllocationType) -> MaybeDirectHandle<String> {
        let mut byte_length: u32 = 0;
        let mut bytes = ConstVector::<u8>::new();
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut byte_length) {
            return MaybeDirectHandle::new();
        }
        // byte_length is checked in read_raw_bytes.
        if !Maybe::<ConstVector<u8>>::to_ptr_2(&Self::read_raw_bytes(this, byte_length as usize), &raw mut bytes) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_maybe_handle(FactoryBase::<Factory>::new_string_from_one_byte(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            bytes,
            allocation,
        ))
    }

    pub unsafe fn read_two_byte_string(this: *mut Self, allocation: AllocationType) -> MaybeDirectHandle<String> {
        let mut byte_length: u32 = 0;
        let mut bytes = ConstVector::<u8>::new();
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut byte_length) {
            return MaybeDirectHandle::new();
        }
        // byte_length is checked in read_raw_bytes.
        if byte_length as usize % size_of::<u16>() != 0
            || !Maybe::<ConstVector<u8>>::to_ptr_2(&Self::read_raw_bytes(this, byte_length as usize), &raw mut bytes)
        {
            return MaybeDirectHandle::new();
        }
        // Allocate an uninitialized string so that we can do a raw memcpy into the
        // string on the heap (regardless of alignment).
        if byte_length == 0 {
            return MaybeDirectHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let mut string = DirectHandle::<SeqTwoByteString>::new();
        if !FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            (byte_length as usize / size_of::<u16>()) as u32,
            allocation,
            AllocationHint::new(),
        )
        .to_handle_direct_handle(&raw mut string)
        {
            return MaybeDirectHandle::new();
        }
        // Copy the bytes directly into the new string.
        // Warning: this uses host endianness.
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        rt::memcpy(
            SeqTwoByteString::get_chars(string.arrow().arrow().arrow(), no_gc) as *mut rt::c_void,
            bytes.begin() as *const rt::c_void,
            bytes.size(),
        );
        MaybeDirectHandle::from_direct_handle_seq_two_byte_string(string)
    }

    pub unsafe fn read_js_object(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, MaybeDirectHandle::<JSObject>::new());
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory((*this).isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_object(object));
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        if !Maybe::<u32>::to(
            &Self::read_js_object_properties(this, object, serialization_tag::END_JS_OBJECT, true),
            &raw mut num_properties,
        ) || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_num_properties)
            || num_properties != expected_num_properties
        {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_direct_handle::<JSObject>(
            &raw mut scope,
            object,
        ))
    }

    pub unsafe fn read_sparse_js_array(this: *mut Self) -> MaybeDirectHandle<JSArray> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, MaybeDirectHandle::<JSArray>::new());
        let mut length: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut length) {
            return MaybeDirectHandle::new();
        }
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
            Isolate::factory((*this).isolate),
            0,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        maybe_return!(JSArray::set_length_isolate((*this).isolate, array, length), MaybeDirectHandle::<JSArray>::new());
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_array(array));
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::to(
            &Self::read_js_object_properties(
                this,
                DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                serialization_tag::END_SPARSE_JS_ARRAY,
                false,
            ),
            &raw mut num_properties,
        ) || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_num_properties)
            || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_length)
            || num_properties != expected_num_properties
            || length != expected_length
        {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_direct_handle::<JSArray>(
            &raw mut scope,
            array,
        ))
    }

    pub unsafe fn read_dense_js_array(this: *mut Self) -> MaybeDirectHandle<JSArray> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, MaybeDirectHandle::<JSArray>::new());
        // We shouldn't permit an array larger than the biggest we can request from
        // V8. As an additional sanity check, since each entry will take at least one
        // byte to encode, if there are fewer bytes than that we can also fail fast.
        let mut length: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut length)
            || length > FixedArray::MAX_LENGTH
            || length as usize > rt::ptr_diff((*this).end, (*this).position) as usize
        {
            return MaybeDirectHandle::new();
        }
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_elements_kind(
            Isolate::factory((*this).isolate),
            ElementsKind::HOLEY_ELEMENTS,
            length,
            length,
            ArrayStorageAllocationMode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            AllocationType::Young,
        ));
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_array(array));
        let elements = DirectHandle::<FixedArray>::with_object(
            cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                array.arrow().arrow().arrow() as *const JSObject,
            )),
            (*this).isolate,
        );
        let elements_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            elements.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < length {
            'next: {
                let mut tag: SerializationTag = 0;
                if Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag) && tag == serialization_tag::THE_HOLE {
                    Self::consume_tag(this, serialization_tag::THE_HOLE);
                    break 'next;
                }
                let mut element = DirectHandle::<Object>::new();
                if !Self::read_object(this).to_handle(&raw mut element) {
                    return MaybeDirectHandle::new();
                }
                // Serialization versions less than 11 encode the hole the same as
                // undefined. For consistency with previous behavior, store these as the
                // hole. Past version 11, undefined means undefined.
                if (*this).version < 11 && is_undefined_object(element.deref_object()) {
                    break 'next;
                }
                // Safety check.
                if i >= elements_length {
                    return MaybeDirectHandle::new();
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    element.deref_object(),
                    DEFAULT_MODE,
                );
            }
            i += 1;
        }
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::to(
            &Self::read_js_object_properties(
                this,
                DirectHandle::<JSObject>::from_direct_handle_js_array(array),
                serialization_tag::END_DENSE_JS_ARRAY,
                false,
            ),
            &raw mut num_properties,
        ) || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_num_properties)
            || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_length)
            || num_properties != expected_num_properties
            || length != expected_length
        {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_direct_handle::<JSArray>(
            &raw mut scope,
            array,
        ))
    }

    pub unsafe fn read_js_date(this: *mut Self) -> MaybeDirectHandle<JSDate> {
        let mut value = 0.0f64;
        if !Maybe::<f64>::to(&Self::read_double(this), &raw mut value) {
            return MaybeDirectHandle::new();
        }
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut date = DirectHandle::<JSDate>::new();
        if !JSDate::make(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle(Isolate::date_function((*this).isolate)),
            DirectHandle::<JSReceiver>::from_handle_js_function(Isolate::date_function((*this).isolate)),
            value,
        )
        .to_handle(&raw mut date)
        {
            return MaybeDirectHandle::new();
        }
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_date(date));
        MaybeDirectHandle::from_direct_handle(date)
    }

    pub unsafe fn read_js_primitive_wrapper(
        this: *mut Self,
        tag: SerializationTag,
    ) -> MaybeDirectHandle<JSPrimitiveWrapper> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let value: DirectHandle<JSPrimitiveWrapper>;
        match tag {
            serialization_tag::TRUE_OBJECT => {
                value = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
                    Handle<JSObject>,
                    Handle<JSPrimitiveWrapper>,
                    JSPrimitiveWrapper,
                    JSObject,
                >(Factory::new_js_object(
                    Isolate::factory((*this).isolate),
                    DirectHandle::<JSFunction>::from_handle(Isolate::boolean_function((*this).isolate)),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )));
                JSPrimitiveWrapper::set_value(
                    value.arrow().arrow().arrow(),
                    TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_read_only::<True>(
                        ReadOnlyRoots::from_isolate((*this).isolate).true_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::FALSE_OBJECT => {
                value = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
                    Handle<JSObject>,
                    Handle<JSPrimitiveWrapper>,
                    JSPrimitiveWrapper,
                    JSObject,
                >(Factory::new_js_object(
                    Isolate::factory((*this).isolate),
                    DirectHandle::<JSFunction>::from_handle(Isolate::boolean_function((*this).isolate)),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )));
                JSPrimitiveWrapper::set_value(
                    value.arrow().arrow().arrow(),
                    TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_read_only::<False>(
                        ReadOnlyRoots::from_isolate((*this).isolate).false_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::NUMBER_OBJECT => {
                let mut number = 0.0f64;
                if !Maybe::<f64>::to(&Self::read_double(this), &raw mut number) {
                    return MaybeDirectHandle::new();
                }
                value = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
                    Handle<JSObject>,
                    Handle<JSPrimitiveWrapper>,
                    JSPrimitiveWrapper,
                    JSObject,
                >(Factory::new_js_object(
                    Isolate::factory((*this).isolate),
                    DirectHandle::<JSFunction>::from_handle(Isolate::number_function((*this).isolate)),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )));
                let number_object = DirectHandleHeapNumber::from_handle(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    number,
                ));
                JSPrimitiveWrapper::set_value(
                    value.arrow().arrow().arrow(),
                    TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged_union_2::<Union<Smi, HeapNumber>>(
                        number_object.deref_3(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::BIGINT_OBJECT => {
                let mut bigint = DirectHandle::<BigInt>::new();
                if !Self::read_bigint(this).to_handle(&raw mut bigint) {
                    return MaybeDirectHandle::new();
                }
                value = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
                    Handle<JSObject>,
                    Handle<JSPrimitiveWrapper>,
                    JSPrimitiveWrapper,
                    JSObject,
                >(Factory::new_js_object(
                    Isolate::factory((*this).isolate),
                    DirectHandle::<JSFunction>::from_handle(Isolate::bigint_function((*this).isolate)),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )));
                JSPrimitiveWrapper::set_value(
                    value.arrow().arrow().arrow(),
                    TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<BigInt>(bigint.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::STRING_OBJECT => {
                let mut string = DirectHandle::<String>::new();
                if !Self::read_string(this).to_handle(&raw mut string) {
                    return MaybeDirectHandle::new();
                }
                value = DirectHandle::<JSPrimitiveWrapper>::from_handle(cast::<
                    Handle<JSObject>,
                    Handle<JSPrimitiveWrapper>,
                    JSPrimitiveWrapper,
                    JSObject,
                >(Factory::new_js_object(
                    Isolate::factory((*this).isolate),
                    DirectHandle::<JSFunction>::from_handle(Isolate::string_function((*this).isolate)),
                    AllocationType::Young,
                    NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                )));
                JSPrimitiveWrapper::set_value(
                    value.arrow().arrow().arrow(),
                    TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<String>(string.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            _ => {
                unreachable!();
            }
        }
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_primitive_wrapper(value));
        MaybeDirectHandle::from_direct_handle(value)
    }

    pub unsafe fn read_js_regexp(this: *mut Self) -> MaybeDirectHandle<JSRegExp> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut pattern = DirectHandle::<String>::new();
        let mut raw_flags: u32 = 0;
        let mut regexp = DirectHandle::<JSRegExp>::new();
        if !Self::read_string(this).to_handle(&raw mut pattern)
            || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut raw_flags)
        {
            return MaybeDirectHandle::new();
        }
        // Ensure the deserialized flags are valid.
        let mut bad_flags_mask: u32 = u32::MAX << JSRegExp::FLAG_COUNT;
        // Linear is accepted only with the appropriate flag.
        if !(*V8_FLAGS.p()).enable_experimental_regexp_engine.to_bool() {
            bad_flags_mask |= JSRegExpFlag::Linear as u32;
        }
        if (raw_flags & bad_flags_mask) != 0
            || !RegExp::verify_flags(FlagsPropertyHandlerFlags::with_mask(raw_flags as i32))
            || !JSRegExp::make(
                (*this).isolate,
                pattern,
                <Flags<JSRegExpFlag, u32>>::with_mask(raw_flags),
                JSRegExp::NO_BACKTRACK_LIMIT,
            )
            .to_handle(&raw mut regexp)
        {
            return MaybeDirectHandle::new();
        }
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_regexp(regexp));
        MaybeDirectHandle::from_direct_handle(regexp)
    }
}

pub unsafe fn canonicalize_collection_key(isolate: *mut Isolate, key: DirectHandle<Object>) -> DirectHandle<Object> {
    if heap_object::is_string(key.deref_object()) {
        // Deserialized strings are allocated as fresh SeqStrings, whereas
        // OrderedHashTable CSA lookups require string keys to be internalized
        // (compared by pointer equality).
        return DirectHandle::from_direct_handle(Factory::internalize_string_direct_handle_string(
            Isolate::factory(isolate),
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(key),
        ));
    }
    check!(
        !is_heap_number(key.deref_object())
            || HeapNumber::value(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(key.deref_object()).arrow()
            ) != 0.0,
        c"!IsHeapNumber(*key) || Cast<HeapNumber>(*key)->value() != 0.0"
    );
    key
}

impl ValueDeserializer {
    pub unsafe fn read_js_map(this: *mut Self) -> MaybeDirectHandle<JSMap> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, MaybeDirectHandle::<JSMap>::new());
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let map = Factory::new_js_map(Isolate::factory((*this).isolate));
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_map(map));
        // We can populate the table directly because:
        // 1) The resulting object is not observable until deserialization is over, so
        //    we do not need to deal with live iterators.
        // 2) We are populating the table from a serialized source JSMap table, so the
        //    keys are already valid/canonicalized (once strings are internalized) and
        //    do not contain duplicates.
        let mut length: u32 = 0;
        loop {
            let mut tag: SerializationTag = 0;
            if !Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag) {
                return MaybeDirectHandle::new();
            }
            if tag == serialization_tag::END_JS_MAP {
                Self::consume_tag(this, serialization_tag::END_JS_MAP);
                break;
            }
            let _loop_scope = rt::scoped(HandleScope::new((*this).isolate));
            let mut key = DirectHandle::<Object>::new();
            let mut value = DirectHandle::<Object>::new();
            if !Self::read_object(this).to_handle(&raw mut key) || !Self::read_object(this).to_handle(&raw mut value) {
                return MaybeDirectHandle::new();
            }
            key = canonicalize_collection_key((*this).isolate, key);
            let mut table = Handle::<OrderedHashMap>::with_object(
                cast::<TaggedObject, Tagged<OrderedHashMap>, OrderedHashMap, Object>(JSCollection::table(
                    map.arrow().arrow().arrow() as *const JSCollection,
                )),
                (*this).isolate,
            );
            if !OrderedHashMap::add((*this).isolate, table, key, value).to_handle(&raw mut table) {
                return MaybeDirectHandle::new();
            }
            JSCollection::set_table(
                map.arrow().arrow().arrow() as *mut JSCollection,
                TaggedObject::from_tagged_impl(table.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            length = length.wrapping_add(2);
        }
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_length) || length != expected_length {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_direct_handle::<JSMap>(&raw mut scope, map))
    }

    pub unsafe fn read_js_set(this: *mut Self) -> MaybeDirectHandle<JSSet> {
        // If we are at the end of the stack, abort. This function may recurse.
        stack_check!((*this).isolate, MaybeDirectHandle::<JSSet>::new());
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let set = Factory::new_js_set(Isolate::factory((*this).isolate));
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_set(set));
        // We can populate the table directly because:
        // 1) The resulting object is not observable until deserialization is over, so
        //    we do not need to deal with live iterators.
        // 2) We are populating the table from a serialized source JSSet table, so the
        //    keys are already valid/canonicalized (once strings are internalized) and
        //    do not contain duplicates.
        let mut length: u32 = 0;
        loop {
            let mut tag: SerializationTag = 0;
            if !Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag) {
                return MaybeDirectHandle::new();
            }
            if tag == serialization_tag::END_JS_SET {
                Self::consume_tag(this, serialization_tag::END_JS_SET);
                break;
            }
            let _loop_scope = rt::scoped(HandleScope::new((*this).isolate));
            let mut key = DirectHandle::<Object>::new();
            if !Self::read_object(this).to_handle(&raw mut key) {
                return MaybeDirectHandle::new();
            }
            key = canonicalize_collection_key((*this).isolate, key);
            let mut table = DirectHandle::<OrderedHashSet>::with_object(
                cast::<TaggedObject, Tagged<OrderedHashSet>, OrderedHashSet, Object>(JSCollection::table(
                    set.arrow().arrow().arrow() as *const JSCollection,
                )),
                (*this).isolate,
            );
            if !OrderedHashSet::add_direct_handle((*this).isolate, table, key).to_handle(&raw mut table) {
                return MaybeDirectHandle::new();
            }
            JSCollection::set_table(
                set.arrow().arrow().arrow() as *mut JSCollection,
                TaggedObject::from_tagged_impl(table.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            length = length.wrapping_add(1);
        }
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut expected_length) || length != expected_length {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_direct_handle::<JSSet>(&raw mut scope, set))
    }

    pub unsafe fn read_js_array_buffer(
        this: *mut Self,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_resizable: StrongAlias<ResizableFlagTag, bool>,
        is_immutable: bool,
    ) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const is_shared) {
            let mut clone_id: u32 = 0;
            let mut sab_value = Local::<SharedArrayBuffer>::new();
            if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut clone_id)
                || (*this).delegate.is_null()
                || !MaybeLocal::<SharedArrayBuffer>::to_local(
                    &((**((*this).delegate as *const *const ValueDeserializerDelegateVtable))
                        .get_shared_array_buffer_from_id)(
                        (*this).delegate,
                        (*this).isolate as *mut v8_isolate::Isolate,
                        clone_id,
                    ),
                    &raw mut sab_value,
                )
            {
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            let mut array_buffer =
                Utils::open_direct_handle_shared_array_buffer(Local::<SharedArrayBuffer>::deref(&raw const sab_value));
            Self::add_object_with_id(
                this,
                id,
                DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
            );
            rt::scoped!(
                shared_ptr<BackingStore>,
                backing_store = JSArrayBuffer::get_backing_store(array_buffer.arrow().arrow().arrow())
            );
            if backing_store.to_bool() && BackingStore::is_wasm_memory(backing_store.arrow()) {
                JSReceiver::set_integrity_level(
                    (*this).isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
                    FROZEN,
                    ShouldThrow::DontThrow,
                )
                .check();
                let mut resizable_subtag: u8 = 0;
                if !Maybe::<u8>::to(&Self::read_varint_u8(this), &raw mut resizable_subtag) {
                    return MaybeDirectHandle::new();
                }
                if resizable_subtag == wasm_memory_array_buffer_tag::RESIZABLE {
                    JSArrayBuffer::set_is_resizable_by_js(
                        array_buffer.arrow().arrow().arrow(),
                        StrongAlias::<ResizableFlagTag, bool>::from_move(true),
                    );
                    // GSABs don't use byte_length getter; avoid DCHECK from firing.
                    JSArrayBuffer::set_byte_length(array_buffer.arrow().arrow().arrow(), 0);
                    let mut wasm_memory_obj = DirectHandle::<Object>::new();
                    if !Self::read_object(this).to_handle(&raw mut wasm_memory_obj) {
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
                    WasmMemoryObject::fix_up_resizable_array_buffer(
                        cast::<TaggedObject, Tagged<WasmMemoryObject>, WasmMemoryObject, Object>(
                            wasm_memory_obj.deref_object(),
                        )
                        .arrow(),
                        array_buffer.deref(),
                    );
                    Object::set_property_isolate(
                        (*this).isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_array_buffer(array_buffer),
                        DirectHandle::<Name>::from_handle_symbol(
                            FactoryBase::<Factory>::array_buffer_wasm_memory_symbol::<Isolate>(Isolate::factory(
                                (*this).isolate,
                            )
                                as *mut FactoryBase<Factory>),
                        ),
                        wasm_memory_obj,
                        StoreOrigin::MaybeKeyed,
                        nothing_should_throw(),
                    )
                    .check();
                } else if resizable_subtag == wasm_memory_array_buffer_tag::FIXED_LENGTH {
                    let mut byte_length: usize = 0;
                    if !Maybe::<usize>::to(&Self::read_varint_usize(this), &raw mut byte_length) {
                        return MaybeDirectHandle::new();
                    }
                    if byte_length > JSArrayBuffer::byte_length(array_buffer.arrow().arrow().arrow()) {
                        return MaybeDirectHandle::new();
                    }
                    JSArrayBuffer::set_byte_length(array_buffer.arrow().arrow().arrow(), byte_length);
                    JSArrayBuffer::set_max_byte_length(array_buffer.arrow().arrow().arrow(), byte_length);
                } else {
                    return MaybeDirectHandle::new();
                }
            }
            return MaybeDirectHandle::from_direct_handle(array_buffer);
        }
        let mut byte_length: usize = 0;
        if !Self::read_size_t(this, &raw mut byte_length) {
            return MaybeDirectHandle::new();
        }
        let mut max_byte_length = byte_length;
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&raw const is_resizable) {
            if !Self::read_size_t(this, &raw mut max_byte_length) {
                return MaybeDirectHandle::new();
            }
            if byte_length > max_byte_length {
                return MaybeDirectHandle::new();
            }
        }
        if byte_length > rt::ptr_diff((*this).end, (*this).position) as usize {
            return MaybeDirectHandle::new();
        }
        let result = MaybeDirectHandle::<JSArrayBuffer>::from_maybe_handle(
            Factory::new_js_array_buffer_and_backing_store_usize(
                Isolate::factory((*this).isolate),
                byte_length,
                max_byte_length,
                StrongAlias::<InitializedFlagTag, bool>::from_move(false),
                if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&raw const is_resizable) {
                    StrongAlias::<ResizableFlagTag, bool>::from_move(true)
                } else {
                    StrongAlias::<ResizableFlagTag, bool>::from_move(false)
                },
                AllocationType::Young,
            ),
        );
        let mut array_buffer = DirectHandle::<JSArrayBuffer>::new();
        if !result.to_handle(&raw mut array_buffer) {
            return result;
        }
        if is_immutable {
            JSArrayBuffer::make_immutable(array_buffer.arrow().arrow().arrow(), (*this).isolate);
        }
        if byte_length > 0 {
            rt::memcpy(
                JSArrayBuffer::backing_store(array_buffer.arrow().arrow().arrow()),
                (*this).position as *const rt::c_void,
                byte_length,
            );
        }
        (*this).position = (*this).position.add(byte_length);
        Self::add_object_with_id(
            this,
            id,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
        );
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }

    pub unsafe fn read_transferred_js_array_buffer(this: *mut Self) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut transfer_id: u32 = 0;
        let mut transfer_map = DirectHandle::<SimpleNumberDictionary>::new();
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut transfer_id)
            || !(*this).array_buffer_transfer_map.to_handle_direct_handle(&raw mut transfer_map)
        {
            return MaybeDirectHandle::new();
        }
        let index = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::find_entry::<
            u32,
            { NumberDictionaryBaseShape::MATCH_NEEDS_HOLE_CHECK },
            NumberDictionaryBaseShape,
            NumberDictionaryBaseShape,
        >(
            transfer_map.arrow().arrow().arrow() as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            (*this).isolate,
            transfer_id,
        );
        if index.is_not_found() {
            return MaybeDirectHandle::new();
        }
        let array_buffer = DirectHandle::<JSArrayBuffer>::with_object(
            cast::<TaggedObject, Tagged<JSArrayBuffer>, JSArrayBuffer, Object>(Dictionary::<
                SimpleNumberDictionary,
                SimpleNumberDictionaryShape,
            >::value_at::<
                { SimpleNumberDictionary::ENTRY_VALUE_INDEX },
            >(
                transfer_map.arrow().arrow().arrow()
                    as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                index,
            )),
            (*this).isolate,
        );
        Self::add_object_with_id(
            this,
            id,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
        );
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }

    pub unsafe fn read_shared_immutable_js_array_buffer(this: *mut Self) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut backing_store_id: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut backing_store_id) {
            return MaybeDirectHandle::new();
        }
        if backing_store_id as usize >= VectorBackingStore_2::size(&raw const (*this).shared_immutable_backing_stores) {
            return MaybeDirectHandle::new();
        }
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = <shared_ptr<BackingStore>>::new_copy(*VectorBackingStore_2::index(
                &raw mut (*this).shared_immutable_backing_stores,
                backing_store_id as usize
            ))
        );
        if !backing_store.to_bool() {
            return MaybeDirectHandle::new();
        }
        check!(
            !*StrongAlias::<ResizableFlagTag, bool>::to_bool(&BackingStore::is_resizable_by_js(backing_store.arrow())),
            c"!backing_store->is_resizable_by_js()"
        );
        let array_buffer = DirectHandle::<JSArrayBuffer>::from_handle(Factory::new_js_array_buffer(
            Isolate::factory((*this).isolate),
            <shared_ptr<BackingStore>>::new_move(&raw mut backing_store),
            AllocationType::Young,
        ));
        JSArrayBuffer::make_immutable(array_buffer.arrow().arrow().arrow(), (*this).isolate);
        Self::add_object_with_id(
            this,
            id,
            DirectHandle::<JSReceiver>::from_direct_handle_js_array_buffer(array_buffer),
        );
        MaybeDirectHandle::from_direct_handle(array_buffer)
    }

    pub unsafe fn read_js_array_buffer_view(
        this: *mut Self,
        buffer: DirectHandle<JSArrayBuffer>,
    ) -> MaybeDirectHandle<JSArrayBufferView> {
        let buffer_byte_length = JSArrayBuffer::get_byte_length(buffer.arrow().arrow().arrow());
        let mut tag: u8 = 0;
        let mut byte_offset: usize = 0;
        let mut byte_length: usize = 0;
        let mut flags: u32 = 0;
        if !Maybe::<u8>::to(&Self::read_varint_u8(this), &raw mut tag)
            || !Self::read_size_t(this, &raw mut byte_offset)
            || !Self::read_size_t(this, &raw mut byte_length)
            || byte_offset > buffer_byte_length
            || byte_length > buffer_byte_length.wrapping_sub(byte_offset)
        {
            return MaybeDirectHandle::new();
        }
        let should_read_flags = (*this).version >= 14 || (*this).version_13_broken_data_mode;
        if should_read_flags && !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut flags) {
            return MaybeDirectHandle::new();
        }
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut external_array_type = EXTERNAL_INT8_ARRAY;
        let mut element_size: u32 = 0;
        match tag {
            array_buffer_view_tag::DATA_VIEW => {
                let mut is_length_tracking = false;
                let mut is_backed_by_rab = false;
                if !Self::validate_js_array_buffer_view_flags(
                    this,
                    buffer.deref(),
                    flags,
                    &raw mut is_length_tracking,
                    &raw mut is_backed_by_rab,
                ) {
                    return MaybeDirectHandle::new();
                }
                let data_view = DirectHandle::<JSDataViewOrRabGsabDataView>::from_handle(
                    Factory::new_js_data_view_or_rab_gsab_data_view(
                        Isolate::factory((*this).isolate),
                        buffer,
                        byte_offset,
                        byte_length,
                        is_length_tracking,
                    ),
                );
                check_eq_4!(
                    is_backed_by_rab,
                    JSArrayBufferView::is_backed_by_rab(data_view.arrow().arrow().arrow() as *const JSArrayBufferView),
                    c"is_backed_by_rab == data_view->is_backed_by_rab()"
                );
                check_eq_4!(
                    is_length_tracking,
                    JSArrayBufferView::is_length_tracking(data_view.arrow().arrow().arrow() as *const JSArrayBufferView),
                    c"is_length_tracking == data_view->is_length_tracking()"
                );
                Self::add_object_with_id(
                    this,
                    id,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_data_view_or_rab_gsab_data_view(data_view),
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
        if !Self::validate_js_array_buffer_view_flags(
            this,
            buffer.deref(),
            flags,
            &raw mut is_length_tracking,
            &raw mut is_backed_by_rab,
        ) {
            return MaybeDirectHandle::new();
        }
        let typed_array = DirectHandle::<JSTypedArray>::from_handle(Factory::new_js_typed_array(
            Isolate::factory((*this).isolate),
            external_array_type,
            buffer,
            byte_offset,
            byte_length / element_size as usize,
            is_length_tracking,
        ));
        check_eq_4!(
            is_length_tracking,
            JSArrayBufferView::is_length_tracking(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView),
            c"is_length_tracking == typed_array->is_length_tracking()"
        );
        check_eq_4!(
            is_backed_by_rab,
            JSArrayBufferView::is_backed_by_rab(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView),
            c"is_backed_by_rab == typed_array->is_backed_by_rab()"
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_typed_array(typed_array));
        MaybeDirectHandle::from_direct_handle_js_typed_array(typed_array)
    }

    pub unsafe fn validate_js_array_buffer_view_flags(
        this: *mut Self,
        buffer: Tagged<JSArrayBuffer>,
        serialized_flags: u32,
        is_length_tracking: *mut bool,
        is_backed_by_rab: *mut bool,
    ) -> bool {
        *is_length_tracking = BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>(serialized_flags);
        *is_backed_by_rab = BitFieldBool1U32::decode::<{ BitFieldBool1U32::MASK_BOOL }>(serialized_flags);
        // TODO(marja): When the version number is bumped the next time, check that
        // serialized_flags doesn't contain spurious 1-bits.

        if *is_backed_by_rab || *is_length_tracking {
            if !*StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(buffer.arrow())) {
                return false;
            }
            if *is_backed_by_rab
                && *StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(buffer.arrow()))
            {
                return false;
            }
        }
        // The RAB-ness of the buffer and the TA's "is_backed_by_rab" need to be in
        // sync.
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(buffer.arrow()))
            && !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(buffer.arrow()))
            && !*is_backed_by_rab
        {
            return false;
        }
        true
    }

    pub unsafe fn read_js_error(this: *mut Self) -> MaybeDirectHandle<Object> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut tag: u8 = 0;
        read_next_error_tag!(this, tag);
        // Read error type constructor.
        let constructor: DirectHandle<JSFunction>;
        match tag {
            error_tag::EVAL_ERROR_PROTOTYPE => {
                constructor = DirectHandle::<JSFunction>::from_handle(Isolate::eval_error_function((*this).isolate));
                read_next_error_tag!(this, tag);
            }
            error_tag::RANGE_ERROR_PROTOTYPE => {
                constructor = DirectHandle::<JSFunction>::from_handle(Isolate::range_error_function((*this).isolate));
                read_next_error_tag!(this, tag);
            }
            error_tag::REFERENCE_ERROR_PROTOTYPE => {
                constructor =
                    DirectHandle::<JSFunction>::from_handle(Isolate::reference_error_function((*this).isolate));
                read_next_error_tag!(this, tag);
            }
            error_tag::SYNTAX_ERROR_PROTOTYPE => {
                constructor = DirectHandle::<JSFunction>::from_handle(Isolate::syntax_error_function((*this).isolate));
                read_next_error_tag!(this, tag);
            }
            error_tag::TYPE_ERROR_PROTOTYPE => {
                constructor = DirectHandle::<JSFunction>::from_handle(Isolate::type_error_function((*this).isolate));
                read_next_error_tag!(this, tag);
            }
            error_tag::URI_ERROR_PROTOTYPE => {
                constructor = DirectHandle::<JSFunction>::from_handle(Isolate::uri_error_function((*this).isolate));
                read_next_error_tag!(this, tag);
            }
            _ => {
                // The default prototype in the deserialization side is Error.prototype,
                // so we don't have to do anything here.
                constructor = DirectHandle::<JSFunction>::from_handle(Isolate::error_function((*this).isolate));
            }
        }
        // Check for message property.
        let mut message = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ));
        if tag == error_tag::MESSAGE {
            let mut message_string = DirectHandle::<String>::new();
            if !Self::read_string(this).to_handle(&raw mut message_string) {
                return MaybeDirectHandle::from_maybe_direct_handle::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            message = DirectHandle::<Object>::from_direct_handle(message_string);
            read_next_error_tag!(this, tag);
        }
        // Check for stack property.
        let mut stack = DirectHandleString::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ));
        if tag == error_tag::STACK {
            let mut stack_string = DirectHandle::<String>::new();
            if !Self::read_string(this).to_handle(&raw mut stack_string) {
                return MaybeDirectHandle::from_maybe_direct_handle::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            stack = DirectHandleString::from_direct_handle(stack_string);
            read_next_error_tag!(this, tag);
        }
        // Create error object before adding the cause property.
        let mut error = DirectHandle::<JSObject>::new();
        let no_caller = DirectHandle::<Object>::new();
        let undefined_options = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ));
        if !ErrorUtils::construct_with_mode(
            (*this).isolate,
            constructor,
            DirectHandle::<Object>::from_direct_handle_js_function(constructor),
            message,
            undefined_options,
            FrameSkipMode::SKIP_NONE,
            no_caller,
            StackTraceCollection::Disabled,
        )
        .to_handle_direct_handle(&raw mut error)
        {
            return MaybeDirectHandle::new();
        }
        ErrorUtils::set_formatted_stack(
            (*this).isolate,
            error,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_undefined_union(stack),
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_object(error));
        // Add cause property if needed.
        if tag == error_tag::CAUSE {
            let mut cause = DirectHandle::<Object>::new();
            if !Self::read_object(this).to_handle(&raw mut cause) {
                return MaybeDirectHandle::from_maybe_direct_handle::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            let cause_string =
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::cause_string::<Isolate>(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                ));
            if JSObject::set_own_property_ignore_attributes(error, cause_string, cause, DONT_ENUM).is_null() {
                return MaybeDirectHandle::from_maybe_direct_handle::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            read_next_error_tag!(this, tag);
        }
        if tag != error_tag::END {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle_js_object(error)
    }
}

macro_rules! read_next_error_tag {
    ($this:expr, $tag:expr) => {
        if !crate::include::v8_maybe::Maybe::<u8>::to(
            &crate::src::objects::value_serializer::ValueDeserializer::read_varint_u8($this),
            &raw mut $tag,
        ) {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_maybe_direct_handle::<
                crate::src::objects::js_objects::JSObject,
            >(crate::src::handles::maybe_handles::MaybeDirectHandle::<
                crate::src::objects::js_objects::JSObject,
            >::new());
        }
    };
}
pub(crate) use read_next_error_tag;

impl ValueDeserializer {
    pub unsafe fn read_wasm_module_transfer(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        let mut transfer_id: u32 = 0;
        let mut module_value = Local::<Value>::new();
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut transfer_id)
            || (*this).delegate.is_null()
            || !MaybeLocal::<v8_wasm::WasmModuleObject>::to_local_2::<Value>(
                &((**((*this).delegate as *const *const ValueDeserializerDelegateVtable)).get_wasm_module_from_id)(
                    (*this).delegate,
                    (*this).isolate as *mut v8_isolate::Isolate,
                    transfer_id,
                ),
                &raw mut module_value,
            )
        {
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let module = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const module_value) as *const Data),
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_object(module));
        MaybeDirectHandle::from_direct_handle(module)
    }

    pub unsafe fn read_wasm_memory(this: *mut Self) -> MaybeDirectHandle<WasmMemoryObject> {
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut maximum_pages: i32 = 0;
        if !Maybe::<i32>::to(&Self::read_zig_zag(this), &raw mut maximum_pages) {
            return MaybeDirectHandle::new();
        }
        let mut memory64_byte: u8 = 0;
        if !Self::read_byte(this, &raw mut memory64_byte) {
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
        if (*this).delegate.is_null() {
            return MaybeDirectHandle::new();
        }
        // To break a cycle on deserialization, we first allocate the
        // `WasmMemoryObject`, then read the `JSArrayBuffer`, then link the two.
        // backing store
        let result = WasmMemoryObject::make(
            (*this).isolate,
            MaybeDirectHandle::<JSArrayBuffer>::new(),
            <shared_ptr<BackingStore>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            maximum_pages,
            address_type,
            MaybeDirectHandle::<Map>::new(),
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_wasm_memory_object(result));
        // Now read the AB.
        let mut buffer_object = DirectHandle::<Object>::new();
        if !Self::read_object_internal(this).to_handle(&raw mut buffer_object) {
            return MaybeDirectHandle::new();
        }
        if !is_js_array_buffer(buffer_object.deref_object()) {
            return MaybeDirectHandle::new();
        }
        let buffer = cast::<DirectHandle<Object>, DirectHandle<JSArrayBuffer>, JSArrayBuffer, Object>(buffer_object);
        if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&JSArrayBuffer::is_shared(buffer.arrow().arrow().arrow())) {
            return MaybeDirectHandle::new();
        }
        // If the memory was grown in the meantime, the JSArrayBuffer we just read
        // might be stale. In that case, we don't link it to the WasmMemoryObject, so
        // the first access to the `buffer` property will create a fresh
        // JSArrayBuffer with the correct length.
        // We use get_byte_length() here because for resizable shared buffers,
        // byte_length() will trigger a DCHECK.
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = JSArrayBuffer::get_backing_store(buffer.arrow().arrow().arrow())
        );
        // Update the managed backing store first.
        CppGCManaged::<BackingStore>::set_managed_object::<{ TypeIdForManaged::<BackingStore>::VALUE as u32 }>(
            WasmMemoryObject::managed_backing_store(result.arrow().arrow().arrow()).arrow(),
            <shared_ptr<BackingStore>>::new_copy(backing_store),
            (*this).isolate,
            BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
        );
        // Register the memory object in the isolate and the isolate in the global
        // registry for the backing store. This must happen before we check if the
        // buffer is stale. If it grows between the registration and the check, we
        // will see it's stale. If it grows after the check, we will receive a
        // broadcast and refresh the buffer on the next access.
        GlobalBackingStoreRegistry::add_shared_wasm_memory_object(
            (*this).isolate,
            <shared_ptr<BackingStore>>::new_copy(backing_store),
            result,
        );
        if JSArrayBuffer::get_byte_length(buffer.arrow().arrow().arrow())
            >= BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED)
        {
            // Link the two.
            WasmMemoryObject::set_new_buffer((*this).isolate, result, buffer);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }
}

/// Throws a generic "deserialization failed" exception by default, unless a more
/// specific exception has already been thrown.
pub unsafe fn throw_deserialization_exception_if_none_pending(isolate: *mut Isolate) {
    if !Isolate::has_exception(isolate) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_error(Isolate::factory(isolate), MessageTemplate::DataCloneDeserializationError)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
}

impl ValueDeserializer {
    pub unsafe fn read_shared_object(this: *mut Self) -> MaybeDirectHandle<HeapObject> {
        stack_check!((*this).isolate, MaybeDirectHandle::<HeapObject>::new());
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let mut shared_object_id: u32 = 0;
        if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut shared_object_id) {
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        if (*this).delegate.is_null() {
            throw_deserialization_exception_if_none_pending((*this).isolate);
            return MaybeDirectHandle::new();
        }
        if (*this).shared_object_conveyor.is_null() {
            let conveyor: *const SharedValueConveyor = ((**((*this).delegate
                as *const *const ValueDeserializerDelegateVtable))
                .get_shared_value_conveyor)(
                (*this).delegate, (*this).isolate as *mut v8_isolate::Isolate
            );
            if conveyor.is_null() {
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::new();
            }
            (*this).shared_object_conveyor = (*conveyor).private.get();
        }
        let shared_object = DirectHandle::<HeapObject>::with_object_heap_object(
            SharedObjectConveyorHandles::get_persisted((*this).shared_object_conveyor, shared_object_id),
            (*this).isolate,
        );
        Self::add_object_with_id(
            this,
            id,
            cast::<DirectHandle<HeapObject>, DirectHandle<JSReceiver>, JSReceiver, HeapObject>(shared_object),
        );
        MaybeDirectHandle::from_direct_handle(shared_object)
    }

    pub unsafe fn read_host_object(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        if (*this).delegate.is_null() {
            return MaybeDirectHandle::new();
        }
        stack_check!((*this).isolate, MaybeDirectHandle::<JSObject>::new());
        let id = (*this).next_id;
        (*this).next_id = id.wrapping_add(1);
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        let mut object = Local::<v8_object::Object>::new();
        if !MaybeLocal::<v8_object::Object>::to_local(
            &((**((*this).delegate as *const *const ValueDeserializerDelegateVtable)).read_host_object)(
                (*this).delegate,
                v8_isolate,
            ),
            &raw mut object,
        ) {
            let isolate = (*this).isolate;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::new();
        }
        let js_object = cast::<DirectHandle<JSReceiver>, DirectHandle<JSObject>, JSObject, JSReceiver>(
            Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(&raw const object)),
        );
        Self::add_object_with_id(this, id, DirectHandle::<JSReceiver>::from_direct_handle_js_object(js_object));
        MaybeDirectHandle::from_direct_handle(js_object)
    }
}

/// Copies a vector of property values into an object, given the map that should
/// be used.
pub unsafe fn commit_properties(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    map: DirectHandle<Map>,
    properties: ConstVector<DirectHandle<Object>>,
) {
    JSObject::allocate_storage_for_map(isolate, object, map);
    let descriptors =
        Map::instance_descriptors(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow());
    let mut range = InternalIndexRange::new(properties.size());
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        // Initializing store.
        JSObject::write_to_field(
            object.arrow().arrow().arrow(),
            i,
            DescriptorArray::get_details(descriptors.arrow(), i),
            (*properties.index(i.raw_value())).deref_object(),
        );
        InternalIndex::inc(&raw mut begin);
    }
}

pub unsafe fn is_valid_object_key(value: TaggedObject, isolate: *mut Isolate) -> bool {
    if is_smi_object(value) {
        return true;
    }
    let instance_type = Map::instance_type(
        HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value).arrow()).arrow(),
    );
    is_name(instance_type) || instance_type::is_heap_number(instance_type)
}

impl ValueDeserializer {
    /// Reads key-value pairs into the object until the specified end tag is
    /// encountered. If successful, returns the number of properties read.
    pub unsafe fn read_js_object_properties(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        end_tag: SerializationTag,
        can_use_transitions: bool,
    ) -> Maybe<u32> {
        let mut num_properties: u32 = 0;
        // Fast path (following map transitions).
        if can_use_transitions {
            let mut transitioning = true;
            let mut map = DirectHandle::<Map>::with_object(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                (*this).isolate,
            );
            rt::scoped!(DirectHandleVector<Object>, properties = DirectHandleVector::<Object>::new((*this).isolate));
            DirectHandleVector::<Object>::reserve(&raw mut properties, 8);
            while transitioning {
                // If there are no more properties, finish.
                let mut tag: SerializationTag = 0;
                if !Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag) {
                    return nothing_6();
                }
                if tag == end_tag {
                    Self::consume_tag(this, end_tag);
                    commit_properties(
                        (*this).isolate,
                        object,
                        map,
                        vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(&raw mut properties)
                            .to_object_direct_handle_vector(),
                    );
                    let _cmp = cmp_lt_impl_lhs_u32(DirectHandleVector::<Object>::size(&raw const properties), u32::MAX);
                    rt::check!(_cmp, v8_fatal, c"properties.size() < std::numeric_limits<uint32_t>::max()");
                    return just_move::<u32>(DirectHandleVector::<Object>::size(&raw const properties) as u32);
                }
                // Determine the key to be used and the target map to transition to, if
                // possible. Transitioning may abort if the key is not a string, or if no
                // transition was found.
                let mut key = DirectHandle::<Object>::new();
                let mut target = DirectHandle::<Map>::new();
                let mut transition_was_found = false;
                let start_position = (*this).position;
                let mut byte_length: u32 = 0;
                if !Maybe::<u8>::to(&Self::read_tag(this), &raw mut tag)
                    || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut byte_length)
                {
                    return nothing_6();
                }
                let mut expected_transition = PairStringDirectHandleMap::new();
                let mut transitions = TransitionsAccessor::new((*this).isolate, map.deref(), false);
                if tag == serialization_tag::ONE_BYTE_STRING {
                    let mut key_chars = ConstVector::<u8>::new();
                    if Maybe::<ConstVector<u8>>::to_ptr_2(
                        &Self::read_raw_bytes(this, byte_length as usize),
                        &raw mut key_chars,
                    ) {
                        PairStringDirectHandleMap::assign_move_(
                            &raw mut expected_transition,
                            &mut TransitionsAccessor::expected_transition::<u8>(&raw mut transitions, key_chars),
                        );
                    }
                } else if tag == serialization_tag::TWO_BYTE_STRING {
                    let mut key_chars = ConstVector::<u16>::new();
                    if Maybe::<ConstVector<u16>>::to_ptr_2(
                        &Self::read_raw_two_bytes(this, byte_length as usize),
                        &raw mut key_chars,
                    ) {
                        PairStringDirectHandleMap::assign_move_(
                            &raw mut expected_transition,
                            &mut TransitionsAccessor::expected_transition::<u16>(&raw mut transitions, key_chars),
                        );
                    }
                } else if tag == serialization_tag::UTF8_STRING {
                    let mut key_chars = ConstVector::<u8>::new();
                    // For ASCII strings, the UTF-8 byte length equals the character
                    // length, so an ASCII string cannot exceed String::MAX_LENGTH.
                    // Non-ASCII or overly long strings fall back to ReadObject() below.
                    if byte_length <= String::MAX_LENGTH
                        && Maybe::<ConstVector<u8>>::to_ptr_2(
                            &Self::read_raw_bytes(this, byte_length as usize),
                            &raw mut key_chars,
                        )
                        && String::is_ascii_2(key_chars.begin(), byte_length)
                    {
                        PairStringDirectHandleMap::assign_move_(
                            &raw mut expected_transition,
                            &mut TransitionsAccessor::expected_transition::<u8>(&raw mut transitions, key_chars),
                        );
                    }
                }
                if !expected_transition.first.is_null() {
                    transition_was_found = true;
                    key = DirectHandle::<Object>::from_direct_handle(expected_transition.first);
                    target = expected_transition.second;
                }
                if !transition_was_found {
                    (*this).position = start_position;
                    if !Self::read_object(this).to_handle(&raw mut key)
                        || !is_valid_object_key(key.deref_object(), (*this).isolate)
                    {
                        return nothing_6();
                    }
                    if heap_object::is_string(key.deref_object()) {
                        key = DirectHandle::<Object>::from_direct_handle(
                            Factory::internalize_string_direct_handle_string(
                                Isolate::factory((*this).isolate),
                                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(key),
                            ),
                        );
                        // Don't reuse |transitions| because it could be stale.
                        transitioning = TransitionsAccessor::find_transition_to_field(
                            &mut TransitionsAccessor::new((*this).isolate, map.deref(), false),
                            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(key),
                        )
                        .to_handle_direct_handle(&raw mut target);
                    } else {
                        transitioning = false;
                    }
                }
                // Read the value that corresponds to it.
                let mut value = DirectHandle::<Object>::new();
                if !Self::read_object(this).to_handle(&raw mut value) {
                    return nothing_6();
                }
                // If still transitioning and the value fits the field representation
                // (though generalization may be required), store the property value so
                // that we can copy them all at once. Otherwise, stop transitioning.
                if transitioning {
                    // Deserializaton of |value| might have deprecated current |target|,
                    // ensure we are working with the up-to-date version.
                    target = Map::update((*this).isolate, target);
                    if !Map::is_dictionary_map(target.arrow().arrow().arrow()) {
                        let descriptor = InternalIndex::new(DirectHandleVector::<Object>::size(&raw const properties));
                        let details = DescriptorArray::get_details(
                            Map::instance_descriptors(target.arrow().arrow().arrow()).arrow(),
                            descriptor,
                        );
                        let expected_representation = details.representation();
                        if Object::fits_representation(value.deref_object(), expected_representation, true) {
                            if expected_representation.is_heap_object()
                                && !FieldType::now_contains(
                                    DescriptorArray::get_field_type(
                                        Map::instance_descriptors(target.arrow().arrow().arrow()).arrow(),
                                        descriptor,
                                    ),
                                    value,
                                )
                            {
                                let value_type = Object::optimal_type(
                                    value.deref_object(),
                                    (*this).isolate,
                                    expected_representation,
                                );
                                MapUpdater::generalize_field_isolate(
                                    (*this).isolate,
                                    target,
                                    descriptor,
                                    details.constness(),
                                    expected_representation,
                                    value_type,
                                );
                            }
                            DirectHandleVector::<Object>::push_back(&raw mut properties, value);
                            map = target;
                            continue;
                        }
                    }
                    transitioning = false;
                }
                // Fell out of transitioning fast path. Commit the properties gathered so
                // far, and then start setting properties slowly instead.
                let _cmp = cmp_lt_impl_lhs_u32(DirectHandleVector::<Object>::size(&raw const properties), u32::MAX);
                rt::check!(_cmp, v8_fatal, c"properties.size() < std::numeric_limits<uint32_t>::max()");
                check!(!Map::is_dictionary_map(map.arrow().arrow().arrow()), c"!map->is_dictionary_map()");
                commit_properties(
                    (*this).isolate,
                    object,
                    map,
                    vector_of::<DirectHandleVector<Object>, DirectHandle<Object>>(&raw mut properties)
                        .to_object_direct_handle_vector(),
                );
                num_properties = DirectHandleVector::<Object>::size(&raw const properties) as u32;
                // We checked earlier that is_valid_object_key(key).
                rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>((*this).isolate, key));
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        (*this).isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                        *lookup_key,
                        LookupIteratorConfiguration::OWN
                    )
                );
                if !matches!(LookupIterator::state(it), LookupIteratorState::NOT_FOUND)
                    || JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        NONE,
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    )
                    .is_null()
                {
                    return nothing_6();
                }
                num_properties = num_properties.wrapping_add(1);
            }
            // At this point, transitioning should be done, but at least one property
            // should have been written (in the zero-property case, there is an early
            // return).
        }
        // Slow path.
        loop {
            {
                let mut tag: SerializationTag = 0;
                if !Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag) {
                    return nothing_6();
                }
                if tag == end_tag {
                    Self::consume_tag(this, end_tag);
                    return just::<u32>(num_properties);
                }
                let mut key = DirectHandle::<Object>::new();
                if !Self::read_object(this).to_handle(&raw mut key)
                    || !is_valid_object_key(key.deref_object(), (*this).isolate)
                {
                    return nothing_6();
                }
                let mut value = DirectHandle::<Object>::new();
                if !Self::read_object(this).to_handle(&raw mut value) {
                    return nothing_6();
                }
                // We checked earlier that is_valid_object_key(key).
                rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>((*this).isolate, key));
                rt::local!(
                    it = LookupIterator::construct_with_key(
                        (*this).isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                        *lookup_key,
                        LookupIteratorConfiguration::OWN
                    )
                );
                if !matches!(LookupIterator::state(it), LookupIteratorState::NOT_FOUND)
                    || JSObject::define_own_property_ignore_attributes_object_direct_handle(
                        it,
                        value,
                        NONE,
                        AccessorInfoHandling::DONT_FORCE_FIELD,
                        EnforceDefineSemantics::Set,
                    )
                    .is_null()
                {
                    return nothing_6();
                }
            }
            num_properties = num_properties.wrapping_add(1);
        }
    }

    /// Manipulating the map from IDs to reified objects.
    pub unsafe fn has_object_with_id(this: *mut Self, id: u32) -> bool {
        id < *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            (*this).id_map.arrow().arrow() as *const FixedArrayBase,
        )) && !is_the_hole_object(<TaggedArrayBase<FixedArray, Object>>::get(
            (*this).id_map.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            id,
        ))
    }

    pub unsafe fn get_object_with_id(this: *mut Self, id: u32) -> MaybeDirectHandle<JSReceiver> {
        if id
            >= *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                (*this).id_map.arrow().arrow() as *const FixedArrayBase,
            ))
        {
            return MaybeDirectHandle::new();
        }
        let value = <TaggedArrayBase<FixedArray, Object>>::get(
            (*this).id_map.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            id,
        );
        if is_the_hole_object(value) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(value),
            (*this).isolate,
        ))
    }

    pub unsafe fn add_object_with_id(this: *mut Self, id: u32, object: DirectHandle<JSReceiver>) {
        let new_array = DirectHandle::<FixedArray>::from_handle(FixedArray::set_and_grow_handle(
            (*this).isolate,
            (*this).id_map,
            id,
            DirectHandle::<Object>::from_direct_handle_js_receiver(object),
        ));
        // If the dictionary was reallocated, update the global handle.
        if !new_array.is_identical_to::<FixedArray>((*this).id_map) {
            GlobalHandles::destroy_with_location((*this).id_map.base.location());
            (*this).id_map =
                GlobalHandles::create::<FixedArray>(Isolate::global_handles((*this).isolate), new_array.deref());
        }
    }
}

pub unsafe fn set_properties_from_key_value_pairs(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    data: *mut DirectHandle<Object>,
    num_properties: u32,
) -> Maybe<bool> {
    let mut i: u32 = 0;
    while i < 2u32.wrapping_mul(num_properties) {
        {
            let key = *data.offset(i as isize);
            if !is_valid_object_key(key.deref_object(), isolate) {
                return nothing_bool();
            }
            let value = *data.offset((i + 1) as isize);
            rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(object),
                    *lookup_key,
                    LookupIteratorConfiguration::OWN
                )
            );
            if !matches!(LookupIterator::state(it), LookupIteratorState::NOT_FOUND)
                || JSObject::define_own_property_ignore_attributes_object_direct_handle(
                    it,
                    value,
                    NONE,
                    AccessorInfoHandling::DONT_FORCE_FIELD,
                    EnforceDefineSemantics::Set,
                )
                .is_null()
            {
                return nothing_bool();
            }
        }
        i = i.wrapping_add(2);
    }
    just_move::<bool>(true)
}

impl ValueDeserializer {
    /// Reads an object, consuming the entire buffer.
    ///
    /// This is required for the legacy "version 0" format, which did not allow
    /// reference deduplication, and instead relied on a "stack" model for
    /// deserializing, with the contents of objects and arrays provided first.
    pub unsafe fn read_object_using_entire_buffer_for_legacy_format(this: *mut Self) -> MaybeDirectHandle<Object> {
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        rt::scoped!(DirectHandleVector<Object>, stack = DirectHandleVector::<Object>::new((*this).isolate));
        while (*this).position < (*this).end {
            let mut tag: SerializationTag = 0;
            if !Maybe::<u8>::to(&Self::peek_tag(this), &raw mut tag) {
                break;
            }
            let mut new_object = DirectHandle::<Object>::new();
            match tag {
                serialization_tag::END_JS_OBJECT => {
                    Self::consume_tag(this, serialization_tag::END_JS_OBJECT);
                    // JS Object: Read the last 2*n values from the stack and use them as
                    // key-value pairs.
                    let mut num_properties: u32 = 0;
                    if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut num_properties)
                        || DirectHandleVector::<Object>::size(&raw const stack) / 2 < num_properties as usize
                    {
                        Isolate::throw(
                            (*this).isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_error(
                                    Isolate::factory((*this).isolate),
                                    MessageTemplate::DataCloneDeserializationError,
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return MaybeDirectHandle::new();
                    }
                    let begin_properties =
                        DirectHandleVector::<Object>::size(&raw const stack).wrapping_sub(2 * num_properties as usize);
                    let js_object = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                        Isolate::factory((*this).isolate),
                        DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
                        AllocationType::Young,
                        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    if num_properties != 0
                        && !set_properties_from_key_value_pairs(
                            (*this).isolate,
                            js_object,
                            DirectHandleVector::<Object>::index(&raw mut stack, begin_properties),
                            num_properties,
                        )
                        .from_maybe(&false)
                    {
                        throw_deserialization_exception_if_none_pending((*this).isolate);
                        return MaybeDirectHandle::new();
                    }
                    DirectHandleVector::<Object>::resize(&raw mut stack, begin_properties);
                    new_object = DirectHandle::<Object>::from_direct_handle_js_object(js_object);
                }
                serialization_tag::END_SPARSE_JS_ARRAY => {
                    Self::consume_tag(this, serialization_tag::END_SPARSE_JS_ARRAY);
                    // Sparse JS Array: Read the last 2*|num_properties| from the stack.
                    let mut num_properties: u32 = 0;
                    let mut length: u32 = 0;
                    if !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut num_properties)
                        || !Maybe::<u32>::to(&Self::read_varint_u32(this), &raw mut length)
                        || DirectHandleVector::<Object>::size(&raw const stack) / 2 < num_properties as usize
                    {
                        Isolate::throw(
                            (*this).isolate,
                            TaggedObject::from_tagged_impl(
                                Factory::new_error(
                                    Isolate::factory((*this).isolate),
                                    MessageTemplate::DataCloneDeserializationError,
                                )
                                .deref()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return MaybeDirectHandle::new();
                    }
                    let js_array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
                        Isolate::factory((*this).isolate),
                        0,
                        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                        AllocationType::Young,
                    ));
                    maybe_return_null!(JSArray::set_length_isolate((*this).isolate, js_array, length));
                    let begin_properties =
                        DirectHandleVector::<Object>::size(&raw const stack).wrapping_sub(2 * num_properties as usize);
                    if num_properties != 0
                        && !set_properties_from_key_value_pairs(
                            (*this).isolate,
                            DirectHandle::<JSObject>::from_direct_handle_js_array(js_array),
                            DirectHandleVector::<Object>::index(&raw mut stack, begin_properties),
                            num_properties,
                        )
                        .from_maybe(&false)
                    {
                        throw_deserialization_exception_if_none_pending((*this).isolate);
                        return MaybeDirectHandle::new();
                    }
                    DirectHandleVector::<Object>::resize(&raw mut stack, begin_properties);
                    new_object = DirectHandle::<Object>::from_direct_handle_js_array(js_array);
                }
                serialization_tag::END_DENSE_JS_ARRAY => {
                    // This was already broken in Chromium, and apparently wasn't missed.
                    Isolate::throw(
                        (*this).isolate,
                        TaggedObject::from_tagged_impl(
                            Factory::new_error(
                                Isolate::factory((*this).isolate),
                                MessageTemplate::DataCloneDeserializationError,
                            )
                            .deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::new();
                }
                _ => {
                    if !Self::read_object(this).to_handle(&raw mut new_object) {
                        return MaybeDirectHandle::new();
                    }
                }
            }
            DirectHandleVector::<Object>::push_back(&raw mut stack, new_object);
        }
        (*this).position = (*this).end;
        if DirectHandleVector::<Object>::size(&raw const stack) != 1 {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::DataCloneDeserializationError,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape_object_direct_handle(
            &raw mut scope,
            *DirectHandleVector::<Object>::index(&raw mut stack, 0),
        ))
    }
}
