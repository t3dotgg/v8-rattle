// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/value-serializer.cc, src/objects/value-serializer.h

use crate::instance_types;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{
    Maybe, Nothing_f64, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_11e2f,
    v8_Nothing_135_2a129, v8_Nothing_135_32b19, v8_Nothing_135_38e2d, v8_Nothing_135_729ab, v8_Nothing_135_9b137,
    v8_Nothing_135_f3b17,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::{
    SharedValueConveyor, ValueDeserializer_Delegate, ValueDeserializer_Delegate_vtable, ValueSerializer_Delegate,
    ValueSerializer_Delegate_vtable, ValueSerializer_SharedImmutableArrayBufferMode,
    value_serializer_shared_immutable_array_buffer_mode,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af};
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_42fc};
use crate::lib::__vector::vector::__Cr_vector_shared_ptr_BackingStore_ac584;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{HeapObjectSizeTag, InitializedFlagTag, ResizableFlagTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_bool_1_1, base_kShift_185f4, base_kShift_41d33};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal};
use crate::src::base::platform::memory::{Free, Realloc};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{VectorOf_265, VectorOf_DirectHandleVector_Object_ref, base_Vector_d161b};
use crate::src::common::assert_scope::{DisallowJavascriptExecution, internal_PerThreadAssertScopeEmpty_a2f5d};
use crate::src::common::globals::{
    AllocationHint, AllocationType, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kExternalBigInt64Array,
    kExternalBigUint64Array, kExternalFloat16Array, kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array,
    kExternalInt32Array, kExternalInt8Array, kExternalUint16Array, kExternalUint32Array, kExternalUint8Array,
    kExternalUint8ClampedArray, new_js_object_type, store_origin,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::base::logging::CmpLTImpl_usize_u32;
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::copies::lib::__algorithm::find::find_1b6b;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::{
    ErrorUtils, MessageFormatter, MessageLocation, SKIP_NONE, error_utils_stack_trace_collection,
};
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, DirectHandle_Number, DirectHandle_Union_Undefined_String_, Handle, HandleScope,
    direct_handle_Object, internal_direct_handle_T_Isolate_ptr_140_5390d,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{Dictionary, SimpleNumberDictionary, SimpleNumberDictionaryShape};
use crate::src::objects::elements_kind::{
    HOLEY_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsBigInt, IsHeapNumber, IsJSArrayBuffer, IsJSRabGsabDataView_Tagged_HeapObject,
    IsJSTypedArray_Tagged_HeapObject, IsString, IsString_Tagged_HeapObject, IsWasmMemoryObject,
};
use crate::src::objects::hole::{HashTableHole, Hole};
use crate::src::objects::instance_type::{
    IsHeapNumber_InstanceType, IsJSReceiver_InstanceType, IsJSTypedArray_InstanceType, IsName_InstanceType,
    IsString_InstanceType,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{
    JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSRabGsabDataView, JSTypedArray,
};
use crate::src::objects::js_collection::{JSCollection, JSMap, JSSet};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSDate, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::managed::{CppGCManaged, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    IsCallable_Tagged_HeapObject, IsSpecialReceiverInstanceType, Object, UPDATE_WRITE_BARRIER, enforce_define_semantics,
};
use crate::src::objects::oddball::{False, Null, Oddball, True, Undefined};
use crate::src::objects::oddball_predicates::{IsFalse, IsTheHole, IsTrue, IsUndefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{DONT_ENUM, ENUMERABLE_STRINGS, FROZEN, NONE, property_location};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String_, String__FlatContent};
use crate::src::objects::tagged::{
    ReadOnly, Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::regexp::regexp::RegExp;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode::utf8_variant;
use crate::src::utils::identity_map::internal_IdentityMap_77165;
use crate::src::wasm::wasm_limits::{kSpecMaxMemory32Pages, kSpecMaxMemory64Pages};
use crate::src::wasm::wasm_module::{AddressType, address_type};
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmModuleObject};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

// WARNING: This serialization format MUST remain backward compatible!
//
// This format is used by APIs to persist values to disk, e.g. IndexedDB.
//
// Backward compatibility means that when the format changes, deserializing
// valid values in the older format must behave identically as before the
// change. To maintain compatibility, either a format change does not affect the
// deserializing behavior of valid values in the older format, or the
// kLatestVersion constant is bumped.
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
pub const kLatestVersion: u32 = 16;

pub unsafe fn BytesNeededForVarint_u32(mut value: u32) -> usize {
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
    pub const kVersion: u8 = 0xFF;
    /// ignore
    pub const kPadding: u8 = 0;
    /// refTableSize:uint32_t (previously used for sanity checks; safe to ignore)
    pub const kVerifyObjectCount: u8 = b'?';
    /// Oddballs (no data).
    pub const kTheHole: u8 = b'-';
    pub const kUndefined: u8 = b'_';
    pub const kNull: u8 = b'0';
    pub const kTrue: u8 = b'T';
    pub const kFalse: u8 = b'F';
    /// Number represented as 32-bit integer, ZigZag-encoded
    /// (like sint32 in protobuf)
    pub const kInt32: u8 = b'I';
    /// Number represented as 32-bit unsigned integer, varint-encoded
    /// (like uint32 in protobuf)
    pub const kUint32: u8 = b'U';
    /// Number represented as a 64-bit double.
    /// Host byte order is used (N.B. this makes the format non-portable).
    pub const kDouble: u8 = b'N';
    /// BigInt. Bitfield:uint32_t, then raw digits storage.
    pub const kBigInt: u8 = b'Z';
    /// byteLength:uint32_t, then raw data
    pub const kUtf8String: u8 = b'S';
    pub const kOneByteString: u8 = b'"';
    pub const kTwoByteString: u8 = b'c';
    /// Reference to a serialized object. objectID:uint32_t
    pub const kObjectReference: u8 = b'^';
    /// Beginning of a JS object.
    pub const kBeginJSObject: u8 = b'o';
    /// End of a JS object. numProperties:uint32_t
    pub const kEndJSObject: u8 = b'{';
    /// Beginning of a sparse JS array. length:uint32_t
    /// Elements and properties are written as key/value pairs, like objects.
    pub const kBeginSparseJSArray: u8 = b'a';
    /// End of a sparse JS array. numProperties:uint32_t length:uint32_t
    pub const kEndSparseJSArray: u8 = b'@';
    /// Beginning of a dense JS array. length:uint32_t
    /// |length| elements, followed by properties as key/value pairs
    pub const kBeginDenseJSArray: u8 = b'A';
    /// End of a dense JS array. numProperties:uint32_t length:uint32_t
    pub const kEndDenseJSArray: u8 = b'$';
    /// Date. millisSinceEpoch:double
    pub const kDate: u8 = b'D';
    /// Boolean object. No data.
    pub const kTrueObject: u8 = b'y';
    pub const kFalseObject: u8 = b'x';
    /// Number object. value:double
    pub const kNumberObject: u8 = b'n';
    /// BigInt object. Bitfield:uint32_t, then raw digits storage.
    pub const kBigIntObject: u8 = b'z';
    /// String object, UTF-8 encoding. byteLength:uint32_t, then raw data.
    pub const kStringObject: u8 = b's';
    /// Regular expression, UTF-8 encoding. byteLength:uint32_t, raw data,
    /// flags:uint32_t.
    pub const kRegExp: u8 = b'R';
    /// Beginning of a JS map.
    pub const kBeginJSMap: u8 = b';';
    /// End of a JS map. length:uint32_t.
    pub const kEndJSMap: u8 = b':';
    /// Beginning of a JS set.
    pub const kBeginJSSet: u8 = 39;
    /// End of a JS set. length:uint32_t.
    pub const kEndJSSet: u8 = b',';
    /// Array buffer. byteLength:uint32_t, then raw data.
    pub const kArrayBuffer: u8 = b'B';
    /// Immutable array buffer. byteLength:uint32_t, then raw data.
    pub const kImmutableArrayBuffer: u8 = b'C';
    /// Shared immutable array buffer (zero-copy for postMessage).
    /// backingStoreID:uint32_t
    pub const kSharedImmutableArrayBuffer: u8 = b'E';
    /// Resizable array buffer. byteLength:uint32_t, maxLength:uint32_t, raw data.
    pub const kResizableArrayBuffer: u8 = b'~';
    /// Array buffer (transferred). transferID:uint32_t
    pub const kArrayBufferTransfer: u8 = b't';
    /// View into an array buffer.
    /// subtag:ArrayBufferViewTag, byteOffset:uint32_t, byteLength:uint32_t
    /// For typed arrays, byteOffset and byteLength must be divisible by the size
    /// of the element.
    /// Note: kArrayBufferView is special, and should have an ArrayBuffer (or an
    /// ObjectReference to one) serialized just before it. This is a quirk arising
    /// from the previous stack-based implementation.
    pub const kArrayBufferView: u8 = b'V';
    /// Shared array buffer. transferID:uint32_t
    pub const kSharedArrayBuffer: u8 = b'u';
    /// A HeapObject shared across Isolates. sharedValueID:uint32_t
    pub const kSharedObject: u8 = b'p';
    /// A wasm module object transfer. next value is its index.
    pub const kWasmModuleTransfer: u8 = b'w';
    /// The delegate is responsible for processing all following data.
    /// This "escapes" to whatever wire format the delegate chooses.
    pub const kHostObject: u8 = 92;
    /// A transferred WebAssembly.Memory object. maximumPages:int32_t, then by
    /// SharedArrayBuffer tag and its data.
    pub const kWasmMemoryTransfer: u8 = b'm';
    /// A list of (subtag: ErrorTag, [subtag dependent data]). See ErrorTag for
    /// details.
    pub const kError: u8 = b'r';
    /// The following tags are reserved because they were in use in Chromium before
    /// the kHostObject tag was introduced in format version 13, at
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
    pub const kLegacyReservedMessagePort: u8 = b'M';
    pub const kLegacyReservedBlob: u8 = b'b';
    pub const kLegacyReservedBlobIndex: u8 = b'i';
    pub const kLegacyReservedFile: u8 = b'f';
    pub const kLegacyReservedFileIndex: u8 = b'e';
    pub const kLegacyReservedDOMFileSystem: u8 = b'd';
    pub const kLegacyReservedFileList: u8 = b'l';
    pub const kLegacyReservedFileListIndex: u8 = b'L';
    pub const kLegacyReservedImageData: u8 = b'#';
    pub const kLegacyReservedImageBitmap: u8 = b'g';
    pub const kLegacyReservedImageBitmapTransfer: u8 = b'G';
    pub const kLegacyReservedOffscreenCanvas: u8 = b'H';
    pub const kLegacyReservedCryptoKey: u8 = b'K';
    pub const kLegacyReservedRTCCertificate: u8 = b'k';
}

pub type ArrayBufferViewTag = u8;
pub mod array_buffer_view_tag {
    pub const kInt8Array: u8 = b'b';
    pub const kUint8Array: u8 = b'B';
    pub const kUint8ClampedArray: u8 = b'C';
    pub const kInt16Array: u8 = b'w';
    pub const kUint16Array: u8 = b'W';
    pub const kInt32Array: u8 = b'd';
    pub const kUint32Array: u8 = b'D';
    pub const kFloat16Array: u8 = b'h';
    pub const kFloat32Array: u8 = b'f';
    pub const kFloat64Array: u8 = b'F';
    pub const kBigInt64Array: u8 = b'q';
    pub const kBigUint64Array: u8 = b'Q';
    pub const kDataView: u8 = b'?';
}

/// Sub-tags only meaningful for error serialization.
pub type ErrorTag = u8;
pub mod error_tag {
    /// The error is an EvalError. No accompanying data.
    pub const kEvalErrorPrototype: u8 = b'E';
    /// The error is a RangeError. No accompanying data.
    pub const kRangeErrorPrototype: u8 = b'R';
    /// The error is a ReferenceError. No accompanying data.
    pub const kReferenceErrorPrototype: u8 = b'F';
    /// The error is a SyntaxError. No accompanying data.
    pub const kSyntaxErrorPrototype: u8 = b'S';
    /// The error is a TypeError. No accompanying data.
    pub const kTypeErrorPrototype: u8 = b'T';
    /// The error is a URIError. No accompanying data.
    pub const kUriErrorPrototype: u8 = b'U';
    /// Followed by message: string.
    pub const kMessage: u8 = b'm';
    /// Followed by a JS object: cause.
    pub const kCause: u8 = b'c';
    /// Followed by stack: string.
    pub const kStack: u8 = b's';
    /// The end of this error information.
    pub const kEnd: u8 = b'.';
}

pub type WasmMemoryArrayBufferTag = u8;
pub mod wasm_memory_array_buffer_tag {
    pub const kFixedLength: u8 = b'f';
    pub const kResizable: u8 = b'r';
}

impl ValueSerializer {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        share_immutable_array_buffer: ValueSerializer_SharedImmutableArrayBufferMode,
    ) {
        Self::ctor_Delegate_ptr(
            this,
            isolate,
            std::ptr::null_mut::<ValueSerializer_Delegate>(),
            share_immutable_array_buffer,
        );
    }

    pub unsafe fn ctor_Delegate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        delegate: *mut ValueSerializer_Delegate,
        share_immutable_array_buffer: ValueSerializer_SharedImmutableArrayBufferMode,
    ) {
        (*this).isolate_ = isolate;
        (*this).delegate_ = delegate;
        (*this).buffer_ = std::ptr::null_mut::<u8>();
        (*this).buffer_size_ = 0;
        (*this).buffer_capacity_ = 0;
        (*this).has_custom_host_objects_ = false;
        (*this).treat_array_buffer_views_as_host_objects_ = false;
        (*this).out_of_memory_ = false;
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator(isolate), c"ValueSerializer".as_ptr());
        (*this).id_map_ = internal_IdentityMap_77165::<u32>::internal_new_Heap_ptr_ZoneAllocationPolicy_a331c(
            Isolate::heap(isolate),
            ZoneAllocationPolicy::new_Zone_ptr(&raw mut (*this).zone_),
        );
        (*this).next_id_ = 0;
        (*this).array_buffer_transfer_map_ =
            internal_IdentityMap_77165::<u32>::internal_new_Heap_ptr_ZoneAllocationPolicy_a331c(
                Isolate::heap(isolate),
                ZoneAllocationPolicy::new_Zone_ptr(&raw mut (*this).zone_),
            );
        (*this).shared_object_conveyor_ = std::ptr::null_mut::<SharedObjectConveyorHandles>();
        (*this).share_immutable_array_buffer_ = share_immutable_array_buffer;
        (*this).shared_immutable_backing_stores_ = __Cr_vector_shared_ptr_BackingStore_ac584::new();
        if !(*this).delegate_.is_null() {
            let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
            (*this).has_custom_host_objects_ = ((**((*this).delegate_
                as *const *const ValueSerializer_Delegate_vtable))
                .HasCustomHostObject)((*this).delegate_, v8_isolate);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            if !(*this).delegate_.is_null() {
                ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable)).FreeBufferMemory)(
                    (*this).delegate_,
                    (*this).buffer_ as *mut rt::c_void,
                );
            } else {
                Free((*this).buffer_ as *mut rt::c_void);
            }
        }
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_dtor_9a447(&raw mut (*this).shared_immutable_backing_stores_);
        internal_IdentityMap_77165::<u32>::internal_dtor_62c80(&raw mut (*this).array_buffer_transfer_map_);
        internal_IdentityMap_77165::<u32>::internal_dtor_62c80(&raw mut (*this).id_map_);
        Zone::dtor(&raw mut (*this).zone_);
    }

    /// Writes out a header, which includes the format version.
    pub unsafe fn WriteHeader(this: *mut Self) {
        Self::WriteTag(this, serialization_tag::kVersion);
        Self::WriteVarint_u32(this, kLatestVersion);
    }

    /// Indicate whether to treat ArrayBufferView objects as host objects,
    /// i.e. pass them to Delegate::WriteHostObject. This should not be
    /// called when no Delegate was passed.
    ///
    /// The default is not to treat ArrayBufferViews as host objects.
    pub unsafe fn SetTreatArrayBufferViewsAsHostObjects(this: *mut Self, mode: bool) {
        (*this).treat_array_buffer_views_as_host_objects_ = mode;
    }

    /// Writing the wire format.
    pub unsafe fn WriteTag(this: *mut Self, tag: SerializationTag) {
        let mut raw_tag = tag;
        Self::WriteRawBytes(this, &raw mut raw_tag as *const rt::c_void, size_of::<u8>());
    }

    pub unsafe fn WriteVarint_u8(this: *mut Self, mut value: u8) {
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
        Self::WriteRawBytes(
            this,
            &raw mut stack_buffer as *const rt::c_void,
            rt::ptr_diff(next_byte, &raw mut stack_buffer as *const u8) as usize,
        );
    }

    pub unsafe fn WriteVarint_u32(this: *mut Self, mut value: u32) {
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
        Self::WriteRawBytes(
            this,
            stack_buffer as *const rt::c_void,
            rt::ptr_diff(next_byte, stack_buffer as *const u8) as usize,
        );
    }

    pub unsafe fn WriteVarint_usize(this: *mut Self, mut value: usize) {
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
        Self::WriteRawBytes(
            this,
            stack_buffer as *const rt::c_void,
            rt::ptr_diff(next_byte, stack_buffer as *const u8) as usize,
        );
    }

    pub unsafe fn WriteZigZag_i32(this: *mut Self, value: i32) {
        // Writes a signed integer as a varint using ZigZag encoding (i.e. 0 is
        // encoded as 0, -1 as 1, 1 as 2, -2 as 3, and so on).
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        // Note that this implementation relies on the right shift being arithmetic.
        Self::WriteVarint_u32(this, ((value << 1) ^ value.wrapping_shr((8 * size_of::<i32>() - 1) as u32)) as u32);
    }

    pub unsafe fn WriteDouble(this: *mut Self, mut value: f64) {
        // Warning: this uses host endianness.
        Self::WriteRawBytes(this, &raw mut value as *const rt::c_void, size_of::<f64>());
    }

    pub unsafe fn WriteOneByteString(this: *mut Self, chars: base_Vector_d161b<u8>) {
        Self::WriteVarint_u32(this, chars.length() as u32);
        Self::WriteRawBytes(
            this,
            chars.begin() as *const rt::c_void,
            (chars.length() as usize).wrapping_mul(size_of::<u8>()),
        );
    }

    pub unsafe fn WriteTwoByteString(this: *mut Self, chars: base_Vector_d161b<u16>) {
        // Warning: this uses host endianness.
        Self::WriteVarint_u32(this, (chars.length() as usize).wrapping_mul(size_of::<u16>()) as u32);
        Self::WriteRawBytes(
            this,
            chars.begin() as *const rt::c_void,
            (chars.length() as usize).wrapping_mul(size_of::<u16>()),
        );
    }

    pub unsafe fn WriteBigIntContents(this: *mut Self, bigint: internal_Tagged_c3d49<BigInt, Tagged_HeapObject>) {
        let bitfield = BigInt::GetBitfieldForSerialization(bigint.op_arrow());
        let bytelength = BigInt::DigitsByteLengthForBitfield(bitfield);
        Self::WriteVarint_u32(this, bitfield);
        let mut dest = std::ptr::null_mut::<u8>();
        if Maybe::<*mut u8>::v8_To_T_const_78c1d(&Self::ReserveRawBytes(this, bytelength), &raw mut dest) {
            BigInt::SerializeDigits(bigint.op_arrow(), dest, bytelength);
        }
    }

    pub unsafe fn WriteRawBytes(this: *mut Self, source: *const rt::c_void, length: usize) {
        let mut dest = std::ptr::null_mut::<u8>();
        if Maybe::<*mut u8>::v8_To_T_const_78c1d(&Self::ReserveRawBytes(this, length), &raw mut dest) && length > 0 {
            rt::memcpy(dest as *mut rt::c_void, source, length);
        }
    }

    pub unsafe fn ReserveRawBytes(this: *mut Self, bytes: usize) -> Maybe<*mut u8> {
        let old_size = (*this).buffer_size_;
        let new_size = old_size.wrapping_add(bytes);
        if new_size > (*this).buffer_capacity_ {
            let mut ok = false;
            if !Maybe::<bool>::v8_To_T_const_78c1d(&Self::ExpandBuffer(this, new_size), &raw mut ok) {
                return v8_Nothing_135_729ab::<u8>();
            }
        }
        (*this).buffer_size_ = new_size;
        v8_Just_T_148_b0ff5::<*mut u8>((*this).buffer_.add(old_size))
    }

    /// Managing allocations of the internal buffer.
    pub unsafe fn ExpandBuffer(this: *mut Self, required_capacity: usize) -> Maybe<bool> {
        let requested_capacity = required_capacity.max((*this).buffer_capacity_.wrapping_mul(2)).wrapping_add(64);
        let mut provided_capacity: usize = 0;
        let new_buffer: *mut rt::c_void;
        if !(*this).delegate_.is_null() {
            new_buffer = ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable))
                .ReallocateBufferMemory)(
                (*this).delegate_,
                (*this).buffer_ as *mut rt::c_void,
                requested_capacity,
                &raw mut provided_capacity,
            );
        } else {
            new_buffer = Realloc((*this).buffer_ as *mut rt::c_void, requested_capacity);
            provided_capacity = requested_capacity;
        }
        if !new_buffer.is_null() {
            (*this).buffer_ = new_buffer as *mut u8;
            (*this).buffer_capacity_ = provided_capacity;
            v8_Just_T_148_b0ff5::<bool>(true)
        } else {
            (*this).out_of_memory_ = true;
            v8_Nothing_135_9b137()
        }
    }

    pub unsafe fn WriteByte(this: *mut Self, value: u8) {
        let mut dest = std::ptr::null_mut::<u8>();
        if Maybe::<*mut u8>::v8_To_T_const_78c1d(&Self::ReserveRawBytes(this, size_of::<u8>()), &raw mut dest) {
            *dest = value;
        }
    }

    /// Publicly exposed wire format writing methods.
    /// These are intended for use within the delegate's WriteHostObject method.
    pub unsafe fn WriteUint32(this: *mut Self, value: u32) { Self::WriteVarint_u32(this, value); }

    pub unsafe fn WriteUint64(this: *mut Self, value: usize) { Self::WriteVarint_usize(this, value); }

    /// Returns the buffer, allocated via the delegate, and its size.
    /// Caller assumes ownership of the buffer.
    pub unsafe fn Release(this: *mut Self) -> pair<*mut u8, usize> {
        let result = __Cr_make_pair_T_T_525_9be21::<*mut u8, usize>((*this).buffer_, (*this).buffer_size_);
        (*this).buffer_ = std::ptr::null_mut::<u8>();
        (*this).buffer_size_ = 0;
        (*this).buffer_capacity_ = 0;
        result
    }

    /// Marks an ArrayBuffer as havings its contents transferred out of band.
    /// Pass the corresponding JSArrayBuffer in the deserializing context to
    /// ValueDeserializer::TransferArrayBuffer.
    pub unsafe fn TransferArrayBuffer(this: *mut Self, transfer_id: u32, array_buffer: DirectHandle<JSArrayBuffer>) {
        internal_IdentityMap_77165::<u32>::Insert_DirectHandle_Object(
            &raw mut (*this).array_buffer_transfer_map_,
            DirectHandle::<Object>::new_T_669::<JSArrayBuffer>(array_buffer),
            transfer_id,
        );
    }

    /// Serializes a V8 object into the buffer.
    pub unsafe fn WriteObject(this: *mut Self, object: DirectHandle<Object>) -> Maybe<bool> {
        // There is no sense in trying to proceed if we've previously run out of
        // memory. Bail immediately, as this likely implies that some write has
        // previously failed and so the buffer is corrupt.
        if (*this).out_of_memory_ {
            return Self::ThrowIfOutOfMemory(this);
        }
        if IsSmi_Tagged_Object(object.internal_op_deref_const_1a7e3()) {
            Self::WriteSmi(
                this,
                Cast_Smi_Object_Tagged(object.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
            );
            return Self::ThrowIfOutOfMemory(this);
        }
        let instance_type = Map::instance_type(
            HeapObject::map(
                Cast_HeapObject_Object_Tagged(object.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )
            .op_arrow(),
        );
        match instance_type {
            instance_types::ODDBALL_TYPE => {
                Self::WriteOddball(
                    this,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Oddball>(
                        object.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                Self::ThrowIfOutOfMemory(this)
            }
            instance_types::HEAP_NUMBER_TYPE => {
                Self::WriteHeapNumber(
                    this,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                        object.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                Self::ThrowIfOutOfMemory(this)
            }
            instance_types::BIGINT_TYPE => {
                Self::WriteBigInt(
                    this,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                        object.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                Self::ThrowIfOutOfMemory(this)
            }
            instance_types::JS_TYPED_ARRAY_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                // Despite being JSReceivers, these have their wrapped buffer serialized
                // first. That makes this logic a little quirky, because it needs to
                // happen before we assign object IDs.
                // TODO(jbroman): It may be possible to avoid materializing a typed
                // array's buffer here.
                let view = internal_Cast_T_SourceLocation_520_cef79::<Object, JSArrayBufferView>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                );
                if internal_IdentityMap_77165::<u32>::Find_DirectHandle_Object(
                    &raw const (*this).id_map_,
                    DirectHandle::<Object>::new_T_669::<JSArrayBufferView>(view),
                )
                .is_null()
                    && !(*this).treat_array_buffer_views_as_host_objects_
                {
                    let buffer: DirectHandle<JSArrayBuffer> = if IsJSTypedArray_InstanceType(instance_type) {
                        DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(JSTypedArray::GetBuffer(
                            internal_Cast_T_SourceLocation_520_cef79::<JSArrayBufferView, JSTypedArray>(
                                view,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                            (*this).isolate_,
                        ))
                    } else {
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArrayBuffer>(
                            internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBuffer, JSArrayBuffer>(
                                JSArrayBufferView::buffer(view.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        )
                    };
                    if !Self::WriteJSReceiver(this, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(buffer))
                        .FromMaybe(&false)
                    {
                        return v8_Nothing_135_9b137();
                    }
                }
                Self::WriteJSReceiver(this, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBufferView>(view))
            }
            instance_types::WASM_CUSTOM_MAP_TYPE => {
                // Like WASM_STRUCT_TYPE in WriteJSReceiver: possibly shared, otherwise
                // not serializable.
                if HeapLayout::InAnySharedSpace(Cast_HeapObject_Object_Tagged(
                    object.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )) {
                    return Self::WriteSharedObject(
                        this,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
                Self::ThrowDataCloneError_DirectHandle_Object(this, message_template::kDataCloneError, object)
            }
            _ => {
                if IsString_InstanceType(instance_type) {
                    Self::WriteString(
                        this,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    Self::ThrowIfOutOfMemory(this)
                } else if IsJSReceiver_InstanceType(instance_type) {
                    Self::WriteJSReceiver(
                        this,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    )
                } else {
                    Self::ThrowDataCloneError_DirectHandle_Object(this, message_template::kDataCloneError, object)
                }
            }
        }
    }

    /// Writing V8 objects of various kinds.
    pub unsafe fn WriteOddball(this: *mut Self, oddball: internal_Tagged_c3d49<Oddball, Tagged_HeapObject>) {
        let tag: SerializationTag = match Oddball::kind(oddball.op_arrow()) {
            Oddball::kUndefined => serialization_tag::kUndefined,
            Oddball::kFalse => serialization_tag::kFalse,
            Oddball::kTrue => serialization_tag::kTrue,
            Oddball::kNull => serialization_tag::kNull,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        Self::WriteTag(this, tag);
    }

    pub unsafe fn WriteSmi(this: *mut Self, smi: Tagged_Smi) {
        Self::WriteTag(this, serialization_tag::kInt32);
        Self::WriteZigZag_i32(this, smi.value());
    }

    pub unsafe fn WriteHeapNumber(this: *mut Self, number: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) {
        Self::WriteTag(this, serialization_tag::kDouble);
        Self::WriteDouble(this, HeapNumber::value(number.op_arrow()));
    }

    pub unsafe fn WriteBigInt(this: *mut Self, bigint: internal_Tagged_c3d49<BigInt, Tagged_HeapObject>) {
        Self::WriteTag(this, serialization_tag::kBigInt);
        Self::WriteBigIntContents(this, bigint);
    }

    pub unsafe fn WriteString(this: *mut Self, mut string: DirectHandle<String_>) {
        string = String_::Flatten_String__DirectHandle((*this).isolate_, string, allocation_type::kYoung);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat,
            string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const flat) {
            let chars = String__FlatContent::ToOneByteVector(&raw const flat);
            Self::WriteTag(this, serialization_tag::kOneByteString);
            Self::WriteOneByteString(this, chars);
        } else if String__FlatContent::IsTwoByte(&raw const flat) {
            let chars = String__FlatContent::ToUC16Vector(&raw const flat);
            let byte_length = (chars.length() as usize).wrapping_mul(size_of::<u16>()) as u32;
            // The existing reading code expects 16-byte strings to be aligned.
            if ((*this).buffer_size_.wrapping_add(1).wrapping_add(BytesNeededForVarint_u32(byte_length)) & 1) != 0 {
                Self::WriteTag(this, serialization_tag::kPadding);
            }
            Self::WriteTag(this, serialization_tag::kTwoByteString);
            Self::WriteTwoByteString(this, chars);
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }

    pub unsafe fn WriteJSReceiver(this: *mut Self, receiver: DirectHandle<JSReceiver>) -> Maybe<bool> {
        // If the object has already been serialized, just write its ID.
        let find_result = internal_IdentityMap_77165::<u32>::FindOrInsert_DirectHandle_Object(
            &raw mut (*this).id_map_,
            DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
        );
        if find_result.already_exists {
            Self::WriteTag(this, serialization_tag::kObjectReference);
            Self::WriteVarint_u32(this, (*find_result.entry).wrapping_sub(1));
            return Self::ThrowIfOutOfMemory(this);
        }
        // Otherwise, allocate an ID for it.
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        *find_result.entry = id.wrapping_add(1);
        // Eliminate callable and exotic objects, which should not be serialized.
        let instance_type = Map::instance_type(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        if IsCallable_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
            || (IsSpecialReceiverInstanceType(instance_type)
                && instance_type != instance_types::JS_SPECIAL_API_OBJECT_TYPE
                && instance_type != instance_types::WASM_STRUCT_TYPE
                && instance_type != instance_types::WASM_ARRAY_TYPE)
        {
            return Self::ThrowDataCloneError_DirectHandle_Object(
                this,
                message_template::kDataCloneError,
                DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
            );
        }
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return v8_Nothing_135_9b137();
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        match instance_type {
            instance_types::JS_ARRAY_TYPE => {
                return Self::WriteJSArray(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArray>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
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
                let js_object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_host_object = Self::IsHostObject(this, js_object);
                if is_host_object.v8_IsNothing_const_179c1() {
                    return is_host_object;
                }
                if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const is_host_object) {
                    return Self::WriteHostObject(this, js_object);
                } else {
                    return Self::WriteJSObject(this, js_object);
                }
            }
            instance_types::JS_SPECIAL_API_OBJECT_TYPE => {
                return Self::WriteHostObject(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::JS_DATE_TYPE => {
                Self::WriteJSDate(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSDate>(
                        receiver.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                return Self::ThrowIfOutOfMemory(this);
            }
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                return Self::WriteJSPrimitiveWrapper(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSPrimitiveWrapper>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::JS_REG_EXP_TYPE => {
                Self::WriteJSRegExp(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSRegExp>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                return Self::ThrowIfOutOfMemory(this);
            }
            instance_types::JS_MAP_TYPE => {
                return Self::WriteJSMap(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSMap>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::JS_SET_TYPE => {
                return Self::WriteJSSet(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSSet>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::JS_ARRAY_BUFFER_TYPE => {
                return Self::WriteJSArrayBuffer(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSArrayBuffer>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
                return Self::ThrowDataCloneError(this, message_template::kDataCloneErrorDetachedArrayBuffer);
            }
            instance_types::JS_TYPED_ARRAY_TYPE
            | instance_types::JS_DATA_VIEW_TYPE
            | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                return Self::WriteJSArrayBufferView(
                    this,
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSArrayBufferView>(
                        receiver.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::JS_ERROR_TYPE => {
                let js_error = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                );
                let is_host_object = Self::IsHostObject(this, js_error);
                if is_host_object.v8_IsNothing_const_179c1() {
                    return is_host_object;
                }
                if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const is_host_object) {
                    return Self::WriteHostObject(this, js_error);
                }
                return Self::WriteJSError(this, js_error);
            }
            instance_types::WASM_MODULE_OBJECT_TYPE => {
                return Self::WriteWasmModule(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, WasmModuleObject>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::WASM_MEMORY_OBJECT_TYPE => {
                return Self::WriteWasmMemory(
                    this,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, WasmMemoryObject>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            }
            instance_types::WASM_STRUCT_TYPE | instance_types::WASM_ARRAY_TYPE => {
                if HeapLayout::InAnySharedSpace(receiver.internal_op_deref_const_6bcd5().base) {
                    return Self::WriteSharedObject(
                        this,
                        DirectHandle::<HeapObject>::new_T_669::<JSReceiver>(receiver),
                    );
                }
            }
            _ => {}
        }
        Self::ThrowDataCloneError_DirectHandle_Object(
            this,
            message_template::kDataCloneError,
            DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
        )
    }

    pub unsafe fn WriteJSObject(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        let can_serialize_fast =
            JSReceiver::HasFastProperties(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ) && *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )) == 0;
        if !can_serialize_fast {
            return Self::WriteJSObjectSlow(this, object);
        }
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).isolate_,
        );
        Self::WriteTag(this, serialization_tag::kBeginJSObject);
        // Write out fast properties as long as they are only data properties and the
        // map doesn't change.
        let mut properties_written: u32 = 0;
        let mut map_changed = false;
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                        i,
                    ),
                    (*this).isolate_,
                );
                if !IsString_Tagged_HeapObject(key.internal_op_deref_const_6bcd5().base) {
                    break 'next;
                }
                let details = DescriptorArray::GetDetails(
                    Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    i,
                );
                if details.IsDontEnum() {
                    break 'next;
                }
                let mut value = DirectHandle::<Object>::new();
                if !map_changed {
                    map_changed = map.internal_op_deref_const_6bcd5().base.base.op_ne::<1>(
                        HeapObject::map(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                        .base
                        .base,
                    );
                }
                if !map_changed && details.location() == property_location::kField {
                    let field_index = FieldIndex::ForDetails(map.internal_op_deref_const_6bcd5(), details);
                    value =
                        DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<
                            JSAny,
                        >(
                            JSObject::RawFastPropertyAt(
                                object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                field_index,
                            ),
                            (*this).isolate_,
                        ));
                } else {
                    // This logic should essentially match WriteJSObjectPropertiesSlow.
                    // If the property is no longer found, do not serialize it.
                    // This could happen if a getter deleted the property.
                    rt::local!(it, LookupIterator);
                    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                        it,
                        (*this).isolate_,
                        DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                        key,
                        LookupIterator::OWN,
                    );
                    if !LookupIterator::IsFound(it) {
                        break 'next;
                    }
                    if !Object::GetProperty(it, false).internal_ToHandle_T_const_35_257d1(&raw mut value) {
                        return v8_Nothing_135_9b137();
                    }
                }
                if !Self::WriteObject(this, DirectHandle::<Object>::new_T_669::<Name>(key)).FromMaybe(&false)
                    || !Self::WriteObject(this, value).FromMaybe(&false)
                {
                    return v8_Nothing_135_9b137();
                }
                properties_written = properties_written.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::WriteTag(this, serialization_tag::kEndJSObject);
        Self::WriteVarint_u32(this, properties_written);
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSObjectSlow(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        Self::WriteTag(this, serialization_tag::kBeginJSObject);
        let mut keys = DirectHandle::<FixedArray>::new();
        let mut properties_written: u32 = 0;
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            (*this).isolate_,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(object),
            key_collection_mode::kOwnOnly,
            ENUMERABLE_STRINGS,
            get_keys_conversion::kKeepNumbers,
            false,
            false,
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut keys)
            || !Maybe::<u32>::v8_To_T_const_78c1d(
                &Self::WriteJSObjectPropertiesSlow(this, object, keys),
                &raw mut properties_written,
            )
        {
            return v8_Nothing_135_9b137();
        }
        Self::WriteTag(this, serialization_tag::kEndJSObject);
        Self::WriteVarint_u32(this, properties_written);
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSArray(this: *mut Self, array: DirectHandle<JSArray>) -> Maybe<bool> {
        let mut length: u32 = 0;
        Object::ToArrayLength(
            JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            &raw mut length,
        );
        // To keep things simple, for now we decide between dense and sparse
        // serialization based on elements kind. A more principled heuristic could
        // count the elements, but would need to take care to note which indices
        // existed (as only indices which were enumerable own properties at this point
        // should be serialized).
        let should_serialize_densely =
            JSObject::HasFastElements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject)
                && !JSObject::HasHoleyElements(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                );
        if should_serialize_densely {
            Self::WriteTag(this, serialization_tag::kBeginDenseJSArray);
            Self::WriteVarint_u32(this, length);
            let mut i: u32 = 0;
            // Fast paths. Note that PACKED_ELEMENTS in particular can bail due to the
            // structure of the elements changing.
            match JSObject::GetElementsKind(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
            ) {
                PACKED_SMI_ELEMENTS => {
                    let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        JSObject::elements(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                    i = 0;
                    while i < length {
                        Self::WriteSmi(
                            this,
                            Cast_Smi_Object_Tagged(
                                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                    elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                    i,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                        );
                        i = i.wrapping_add(1);
                    }
                }
                PACKED_DOUBLE_ELEMENTS => 'switch: {
                    // Elements are empty_fixed_array, not a FixedDoubleArray, if the array
                    // is empty. No elements to encode in this case anyhow.
                    if length == 0 {
                        break 'switch;
                    }
                    let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedDoubleArray>(
                        JSObject::elements(
                            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                    i = 0;
                    while i < length {
                        Self::WriteTag(this, serialization_tag::kDouble);
                        Self::WriteDouble(this, FixedDoubleArray::get_scalar(elements.op_arrow(), i));
                        i = i.wrapping_add(1);
                    }
                }
                PACKED_ELEMENTS => {
                    let old_length = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                        JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
                        (*this).isolate_,
                    );
                    while i < length {
                        if JSArray::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .base
                            .base
                            .op_ne::<1>(old_length.internal_op_deref_const_1a7e3().base)
                            || JSObject::GetElementsKind(
                                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                            ) != PACKED_ELEMENTS
                        {
                            // Fall back to slow path.
                            break;
                        }
                        let mut element = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                                    JSObject::elements(
                                        array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                                    ),
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            ),
                            (*this).isolate_,
                        );
                        if !Self::WriteObject(this, element).FromMaybe(&false) {
                            return v8_Nothing_135_9b137();
                        }
                        i = i.wrapping_add(1);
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
                    rt::local!(it, LookupIterator);
                    LookupIterator::ctor_DirectHandle_JSAny(
                        it,
                        (*this).isolate_,
                        DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
                        i as usize,
                        DirectHandle::<JSAny>::new_T_669::<JSArray>(array),
                        LookupIterator::OWN,
                    );
                    if !LookupIterator::IsFound(it) {
                        // This can happen in the case where an array that was originally dense
                        // became sparse during serialization. It's too late to switch to the
                        // sparse format, but we can mark the elements as absent.
                        Self::WriteTag(this, serialization_tag::kTheHole);
                        break 'next;
                    }
                    if !Object::GetProperty(it, false).internal_ToHandle_T_const_35_257d1(&raw mut element)
                        || !Self::WriteObject(this, element).FromMaybe(&false)
                    {
                        return v8_Nothing_135_9b137();
                    }
                }
                i = i.wrapping_add(1);
            }
            let mut keys = DirectHandle::<FixedArray>::new();
            if !KeyAccumulator::GetKeys_Isolate_ptr(
                (*this).isolate_,
                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                key_collection_mode::kOwnOnly,
                ENUMERABLE_STRINGS,
                get_keys_conversion::kKeepNumbers,
                false,
                true,
            )
            .internal_ToHandle_T_const_35_257d1(&raw mut keys)
            {
                return v8_Nothing_135_9b137();
            }
            let mut properties_written: u32 = 0;
            if !Maybe::<u32>::v8_To_T_const_78c1d(
                &Self::WriteJSObjectPropertiesSlow(this, DirectHandle::<JSObject>::new_T_669::<JSArray>(array), keys),
                &raw mut properties_written,
            ) {
                return v8_Nothing_135_9b137();
            }
            Self::WriteTag(this, serialization_tag::kEndDenseJSArray);
            Self::WriteVarint_u32(this, properties_written);
            Self::WriteVarint_u32(this, length);
        } else {
            Self::WriteTag(this, serialization_tag::kBeginSparseJSArray);
            Self::WriteVarint_u32(this, length);
            let mut keys = DirectHandle::<FixedArray>::new();
            let mut properties_written: u32 = 0;
            if !KeyAccumulator::GetKeys_Isolate_ptr(
                (*this).isolate_,
                DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array),
                key_collection_mode::kOwnOnly,
                ENUMERABLE_STRINGS,
                get_keys_conversion::kKeepNumbers,
                false,
                false,
            )
            .internal_ToHandle_T_const_35_257d1(&raw mut keys)
                || !Maybe::<u32>::v8_To_T_const_78c1d(
                    &Self::WriteJSObjectPropertiesSlow(
                        this,
                        DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                        keys,
                    ),
                    &raw mut properties_written,
                )
            {
                return v8_Nothing_135_9b137();
            }
            Self::WriteTag(this, serialization_tag::kEndSparseJSArray);
            Self::WriteVarint_u32(this, properties_written);
            Self::WriteVarint_u32(this, length);
        }
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSDate(this: *mut Self, date: internal_Tagged_c3d49<JSDate, Tagged_HeapObject>) {
        Self::WriteTag(this, serialization_tag::kDate);
        Self::WriteDouble(this, JSDate::value(date.op_arrow()));
    }

    pub unsafe fn WriteJSPrimitiveWrapper(this: *mut Self, value: DirectHandle<JSPrimitiveWrapper>) -> Maybe<bool> {
        let inner_value = JSPrimitiveWrapper::value(value.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base;
        if IsTrue(inner_value) {
            Self::WriteTag(this, serialization_tag::kTrueObject);
        } else if IsFalse(inner_value) {
            Self::WriteTag(this, serialization_tag::kFalseObject);
        } else if IsNumber(inner_value) {
            Self::WriteTag(this, serialization_tag::kNumberObject);
            Self::WriteDouble(this, Object::NumberValue_Tagged_Object(inner_value));
        } else if IsBigInt(inner_value) {
            Self::WriteTag(this, serialization_tag::kBigIntObject);
            Self::WriteBigIntContents(
                this,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                    inner_value,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else if IsString(inner_value) {
            Self::WriteTag(this, serialization_tag::kStringObject);
            Self::WriteString(
                this,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        inner_value,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                ),
            );
        } else {
            return Self::ThrowDataCloneError_DirectHandle_Object(
                this,
                message_template::kDataCloneError,
                DirectHandle::<Object>::new_T_669::<JSPrimitiveWrapper>(value),
            );
        }
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSRegExp(this: *mut Self, regexp: DirectHandle<JSRegExp>) {
        Self::WriteTag(this, serialization_tag::kRegExp);
        Self::WriteString(
            this,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                JSRegExp::source(
                    regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate((*this).isolate_),
                ),
                (*this).isolate_,
            ),
        );
        Self::WriteVarint_u32(
            this,
            JSRegExp::flags(regexp.op_arrow().internal_op_arrow_const_e867b().op_arrow()).to_u32(),
        );
    }

    pub unsafe fn WriteJSMap(this: *mut Self, js_map: DirectHandle<JSMap>) -> Maybe<bool> {
        // First copy the key-value pairs, since getters could mutate them.
        let table = DirectHandle::<OrderedHashMap>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashMap>(
                JSCollection::table(js_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let length = OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        )
        .wrapping_mul(2);
        let entries = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let raw_table = table.internal_op_deref_const_6bcd5();
        let raw_entries = entries.internal_op_deref_const_6bcd5();
        let hash_table_hole = internal_Tagged_c3d49::<Hole, Tagged_HeapObject>::internal_new_T_768_ad19d::<HashTableHole>(
            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).hash_table_hole_value(),
        );
        let mut result_index: i32 = 0;
        let mut range_1 = OrderedHashTable::<OrderedHashMap, 2>::IterateEntries::<{ OrderedHashMap::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<OrderedHashMap, 2>,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = OrderedHashTable::<OrderedHashMap, 2>::KeyAt::<
                    { OrderedHashMap::kPrefixSize },
                    { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
                >(raw_table.op_arrow() as *mut OrderedHashTable<OrderedHashMap, 2>, entry);
                if key.base.op_eq::<1>(hash_table_hole.base.base) {
                    break 'next;
                }
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    raw_entries.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    result_index as u32,
                    key,
                    kDefaultMode,
                );
                result_index = result_index.wrapping_add(1);
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    raw_entries.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    result_index as u32,
                    OrderedHashMap::ValueAt(raw_table.op_arrow(), entry),
                    kDefaultMode,
                );
                result_index = result_index.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Then write it out.
        Self::WriteTag(this, serialization_tag::kBeginJSMap);
        for i in 0..length {
            if !Self::WriteObject(
                this,
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        entries.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    (*this).isolate_,
                ),
            )
            .FromMaybe(&false)
            {
                return v8_Nothing_135_9b137();
            }
        }
        Self::WriteTag(this, serialization_tag::kEndJSMap);
        Self::WriteVarint_u32(this, length as u32);
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSSet(this: *mut Self, js_set: DirectHandle<JSSet>) -> Maybe<bool> {
        // First copy the element pointers, since getters could mutate them.
        let table = DirectHandle::<OrderedHashSet>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashSet>(
                JSCollection::table(js_set.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let length = OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        );
        let entries = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let raw_table = table.internal_op_deref_const_6bcd5();
        let raw_entries = entries.internal_op_deref_const_6bcd5();
        let hash_table_hole = internal_Tagged_c3d49::<Hole, Tagged_HeapObject>::internal_new_T_768_ad19d::<HashTableHole>(
            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).hash_table_hole_value(),
        );
        let mut result_index: i32 = 0;
        let mut range_1 = OrderedHashTable::<OrderedHashSet, 1>::IterateEntries::<{ OrderedHashSet::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<OrderedHashSet, 1>,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = OrderedHashTable::<OrderedHashSet, 1>::KeyAt::<
                    { OrderedHashSet::kPrefixSize },
                    { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                >(raw_table.op_arrow() as *mut OrderedHashTable<OrderedHashSet, 1>, entry);
                if key.base.op_eq::<1>(hash_table_hole.base.base) {
                    break 'next;
                }
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    raw_entries.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    result_index as u32,
                    key,
                    kDefaultMode,
                );
                result_index = result_index.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Then write it out.
        Self::WriteTag(this, serialization_tag::kBeginJSSet);
        for i in 0..length {
            if !Self::WriteObject(
                this,
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        entries.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i as u32,
                    ),
                    (*this).isolate_,
                ),
            )
            .FromMaybe(&false)
            {
                return v8_Nothing_135_9b137();
            }
        }
        Self::WriteTag(this, serialization_tag::kEndJSSet);
        Self::WriteVarint_u32(this, length as u32);
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSArrayBuffer(this: *mut Self, array_buffer: DirectHandle<JSArrayBuffer>) -> Maybe<bool> {
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            if (*this).delegate_.is_null() {
                return Self::ThrowDataCloneError_DirectHandle_Object(
                    this,
                    message_template::kDataCloneError,
                    DirectHandle::<Object>::new_T_669::<JSArrayBuffer>(array_buffer),
                );
            }
            let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
            let index: Maybe<u32> = ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable))
                .GetSharedArrayBufferId)(
                (*this).delegate_,
                v8_isolate,
                rt::same_bytes(Utils::ToLocalShared(array_buffer)),
            );
            let isolate = (*this).isolate_;
            if Isolate::has_exception(isolate) {
                return v8_Nothing_135_9b137();
            }
            Self::WriteTag(this, serialization_tag::kSharedArrayBuffer);
            Self::WriteVarint_u32(this, Maybe::<u32>::v8_FromJust_const_fc48b(&raw const index));
            // SharedArrayBuffers that are actually WebAssembly memories need special
            // handling because they have metadata that may diverge from their
            // BackingStore's.
            //
            // These are handled by also serializing/deserializing their corresponding
            // WebAssembly.Memory object.
            //
            // See comment for WasmMemoryObject::FixUpResizableArrayBuffer for details.
            let mut backing_store =
                JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _backing_store = rt::guard(&raw mut backing_store);
            if backing_store.__Cr_to_bool_const_8afed() && BackingStore::is_wasm_memory(backing_store.op_arrow()) {
                if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                    array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )) {
                    let memory = Object::GetProperty_Isolate_ptr(
                        (*this).isolate_,
                        DirectHandle::<JSAny>::new_T_669::<JSArrayBuffer>(array_buffer),
                        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                            FactoryBase::<Factory>::internal_array_buffer_wasm_memory_symbol_5cf2d(Isolate::factory(
                                (*this).isolate_,
                            )
                                as *mut FactoryBase<Factory>),
                        ),
                    )
                    .ToHandleChecked();
                    rt::check!(
                        IsWasmMemoryObject(memory.internal_op_deref_const_2e33d()),
                        V8_Fatal,
                        c"IsWasmMemoryObject(*memory)"
                    );
                    Self::WriteVarint_u8(this, wasm_memory_array_buffer_tag::kResizable);
                    if !Self::WriteJSReceiver(
                        this,
                        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(
                            internal_Cast_T_SourceLocation_520_d4b93::<Object, JSReceiver>(
                                memory,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        ),
                    )
                    .FromMaybe(&false)
                    {
                        return v8_Nothing_135_9b137();
                    }
                } else {
                    Self::WriteVarint_u8(this, wasm_memory_array_buffer_tag::kFixedLength);
                    Self::WriteVarint_usize(
                        this,
                        JSArrayBuffer::byte_length(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    );
                }
            }
            return Self::ThrowIfOutOfMemory(this);
        }
        let transfer_entry = internal_IdentityMap_77165::<u32>::Find_DirectHandle_Object(
            &raw const (*this).array_buffer_transfer_map_,
            DirectHandle::<Object>::new_T_669::<JSArrayBuffer>(array_buffer),
        );
        if !transfer_entry.is_null() {
            Self::WriteTag(this, serialization_tag::kArrayBufferTransfer);
            Self::WriteVarint_u32(this, *transfer_entry);
            return Self::ThrowIfOutOfMemory(this);
        }
        if JSArrayBuffer::was_detached(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return Self::ThrowDataCloneError(this, message_template::kDataCloneErrorDetachedArrayBuffer);
        }
        let byte_length =
            JSArrayBuffer::byte_length(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if byte_length > u32::MAX as usize {
            return Self::ThrowDataCloneError_DirectHandle_Object(
                this,
                message_template::kDataCloneError,
                DirectHandle::<Object>::new_T_669::<JSArrayBuffer>(array_buffer),
            );
        }
        let is_resizable =
            JSArrayBuffer::is_resizable_by_js(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const is_resizable) {
            Self::WriteTag(this, serialization_tag::kResizableArrayBuffer);
            Self::WriteVarint_usize(this, byte_length);
            Self::WriteVarint_usize(
                this,
                JSArrayBuffer::max_byte_length(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            Self::WriteRawBytes(
                this,
                JSArrayBuffer::backing_store(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                byte_length,
            );
            return Self::ThrowIfOutOfMemory(this);
        }
        if JSArrayBuffer::is_immutable(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            if (*this).share_immutable_array_buffer_ == value_serializer_shared_immutable_array_buffer_mode::kEnabled
                && (*v8_flags.p()).js_postmessage_share_immutable_arraybuffer.to_bool()
            {
                let mut backing_store =
                    JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                let _backing_store_2 = rt::guard(&raw mut backing_store);
                if backing_store.__Cr_to_bool_const_8afed() {
                    let it = find_1b6b(
                        __Cr_vector_shared_ptr_BackingStore_ac584::begin(
                            &raw mut (*this).shared_immutable_backing_stores_,
                        ),
                        __Cr_vector_shared_ptr_BackingStore_ac584::end(
                            &raw mut (*this).shared_immutable_backing_stores_,
                        ),
                        &raw const backing_store,
                    );
                    let id: u32;
                    if !__Cr_op_eq_T_T_bc68b::<shared_ptr<BackingStore, *mut BackingStore>>(
                        it,
                        __Cr_vector_shared_ptr_BackingStore_ac584::end(
                            &raw mut (*this).shared_immutable_backing_stores_,
                        ),
                    ) {
                        id = __Cr_op_sub_T_T_218_cf9af::<shared_ptr<BackingStore, *mut BackingStore>>(
                            it,
                            __Cr_vector_shared_ptr_BackingStore_ac584::begin(
                                &raw mut (*this).shared_immutable_backing_stores_,
                            ),
                        ) as u32;
                    } else {
                        id = __Cr_vector_shared_ptr_BackingStore_ac584::size(
                            &raw const (*this).shared_immutable_backing_stores_,
                        ) as u32;
                        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_T_83bbd(
                            &raw mut (*this).shared_immutable_backing_stores_,
                            &raw const backing_store,
                        );
                    }
                    Self::WriteTag(this, serialization_tag::kSharedImmutableArrayBuffer);
                    Self::WriteVarint_u32(this, id);
                    return Self::ThrowIfOutOfMemory(this);
                }
            }
            Self::WriteTag(this, serialization_tag::kImmutableArrayBuffer);
        } else {
            Self::WriteTag(this, serialization_tag::kArrayBuffer);
        }
        Self::WriteVarint_usize(this, byte_length);
        Self::WriteRawBytes(
            this,
            JSArrayBuffer::backing_store(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            byte_length,
        );
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSArrayBufferView(
        this: *mut Self,
        view: internal_Tagged_c3d49<JSArrayBufferView, Tagged_HeapObject>,
    ) -> Maybe<bool> {
        if (*this).treat_array_buffer_views_as_host_objects_ {
            return Self::WriteHostObject(
                this,
                DirectHandle::<JSObject>::new_T_669::<JSArrayBufferView>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArrayBufferView>(view, (*this).isolate_),
                ),
            );
        }
        Self::WriteTag(this, serialization_tag::kArrayBufferView);
        let mut tag = array_buffer_view_tag::kInt8Array;
        if IsJSTypedArray_Tagged_HeapObject(view.base) {
            if JSTypedArray::IsOutOfBounds(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBufferView, JSTypedArray>(
                    view,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                return Self::ThrowDataCloneError_DirectHandle_Object(
                    this,
                    message_template::kDataCloneError,
                    DirectHandle::<Object>::new_T_669::<JSArrayBufferView>(
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArrayBufferView>(view, (*this).isolate_),
                    ),
                );
            }
            match JSTypedArray::type_(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBufferView, JSTypedArray>(
                    view,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                kExternalUint8Array => {
                    tag = array_buffer_view_tag::kUint8Array;
                }
                kExternalInt8Array => {
                    tag = array_buffer_view_tag::kInt8Array;
                }
                kExternalUint16Array => {
                    tag = array_buffer_view_tag::kUint16Array;
                }
                kExternalInt16Array => {
                    tag = array_buffer_view_tag::kInt16Array;
                }
                kExternalUint32Array => {
                    tag = array_buffer_view_tag::kUint32Array;
                }
                kExternalInt32Array => {
                    tag = array_buffer_view_tag::kInt32Array;
                }
                kExternalBigUint64Array => {
                    tag = array_buffer_view_tag::kBigUint64Array;
                }
                kExternalBigInt64Array => {
                    tag = array_buffer_view_tag::kBigInt64Array;
                }
                kExternalUint8ClampedArray => {
                    tag = array_buffer_view_tag::kUint8ClampedArray;
                }
                kExternalFloat32Array => {
                    tag = array_buffer_view_tag::kFloat32Array;
                }
                kExternalFloat64Array => {
                    tag = array_buffer_view_tag::kFloat64Array;
                }
                kExternalFloat16Array => {
                    tag = array_buffer_view_tag::kFloat16Array;
                }
                _ => {}
            }
        } else {
            if IsJSRabGsabDataView_Tagged_HeapObject(view.base)
                && JSRabGsabDataView::IsOutOfBounds(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBufferView, JSRabGsabDataView>(
                        view,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            {
                return Self::ThrowDataCloneError_DirectHandle_Object(
                    this,
                    message_template::kDataCloneError,
                    DirectHandle::<Object>::new_T_669::<JSArrayBufferView>(
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArrayBufferView>(view, (*this).isolate_),
                    ),
                );
            }
            tag = array_buffer_view_tag::kDataView;
        }
        Self::WriteVarint_u8(this, tag);
        Self::WriteVarint_usize(this, JSArrayBufferView::byte_offset(view.op_arrow()));
        Self::WriteVarint_usize(this, JSArrayBufferView::byte_length(view.op_arrow()));
        let flags = BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(
            JSArrayBufferView::is_length_tracking(view.op_arrow()),
        ) | BitField_bool_1_1::base_encode_bool_2f93b::<{ base_kShift_41d33 }>(
            JSArrayBufferView::is_backed_by_rab(view.op_arrow()),
        );
        Self::WriteVarint_u32(this, flags);
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteJSError(this: *mut Self, error: DirectHandle<JSObject>) -> Maybe<bool> {
        let mut stack = DirectHandle::<Object>::new();
        let mut message_desc = PropertyDescriptor::new();
        let message_found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
            (*this).isolate_,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(error),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_message_string_ed18c(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut message_desc,
        );
        if message_found.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        let mut cause_desc = PropertyDescriptor::new();
        let cause_found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
            (*this).isolate_,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(error),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_cause_string_76742(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut cause_desc,
        );
        Self::WriteTag(this, serialization_tag::kError);
        let mut name_object = DirectHandle::<Object>::new();
        if !JSReceiver::GetProperty(
            (*this).isolate_,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(error),
            c"name".as_ptr(),
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut name_object)
        {
            return v8_Nothing_135_9b137();
        }
        let mut name = DirectHandle::<String_>::new();
        if !Object::ToString_Object_DirectHandle((*this).isolate_, name_object)
            .internal_ToHandle_T_const_282_87837(&raw mut name)
        {
            return v8_Nothing_135_9b137();
        }
        if String_::IsOneByteEqualTo(
            name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"EvalError".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::WriteVarint_u8(this, error_tag::kEvalErrorPrototype);
        } else if String_::IsOneByteEqualTo(
            name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"RangeError".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::WriteVarint_u8(this, error_tag::kRangeErrorPrototype);
        } else if String_::IsOneByteEqualTo(
            name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ReferenceError".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::WriteVarint_u8(this, error_tag::kReferenceErrorPrototype);
        } else if String_::IsOneByteEqualTo(
            name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"SyntaxError".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::WriteVarint_u8(this, error_tag::kSyntaxErrorPrototype);
        } else if String_::IsOneByteEqualTo(
            name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"TypeError".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::WriteVarint_u8(this, error_tag::kTypeErrorPrototype);
        } else if String_::IsOneByteEqualTo(
            name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"URIError".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            Self::WriteVarint_u8(this, error_tag::kUriErrorPrototype);
        } else {
            // The default prototype in the deserialization side is Error.prototype, so
            // we don't have to do anything here.
        }
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const message_found)
            && PropertyDescriptor::IsDataDescriptor(&raw mut message_desc)
        {
            let mut message = DirectHandle::<String_>::new();
            if !Object::ToString_JSAny_Handle((*this).isolate_, PropertyDescriptor::value(&raw const message_desc))
                .internal_ToHandle_T_const_35_257d1(&raw mut message)
            {
                return v8_Nothing_135_9b137();
            }
            Self::WriteVarint_u8(this, error_tag::kMessage);
            Self::WriteString(this, message);
        }
        if !Object::GetProperty_Isolate_ptr(
            (*this).isolate_,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(error),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_stack_string_9ad1f(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut stack)
        {
            return v8_Nothing_135_9b137();
        }
        if IsString(stack.internal_op_deref_const_1a7e3()) {
            Self::WriteVarint_u8(this, error_tag::kStack);
            Self::WriteString(
                this,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(stack, SourceLocation::CurrentIfDebug()),
            );
        }
        // The {cause} can self-reference the error. We add at the end, so that we can
        // create the Error first when deserializing.
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const cause_found)
            && PropertyDescriptor::IsDataDescriptor(&raw mut cause_desc)
        {
            let cause = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(PropertyDescriptor::value(
                &raw const cause_desc,
            ));
            Self::WriteVarint_u8(this, error_tag::kCause);
            if !Self::WriteObject(this, cause).FromMaybe(&false) {
                return v8_Nothing_135_9b137();
            }
        }
        Self::WriteVarint_u8(this, error_tag::kEnd);
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteWasmModule(this: *mut Self, object: DirectHandle<WasmModuleObject>) -> Maybe<bool> {
        if (*this).delegate_.is_null() {
            return Self::ThrowDataCloneError_DirectHandle_Object(
                this,
                message_template::kDataCloneError,
                DirectHandle::<Object>::new_T_669::<WasmModuleObject>(object),
            );
        }
        let transfer_id: Maybe<u32> = ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable))
            .GetWasmModuleTransferId)(
            (*this).delegate_,
            (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            rt::same_bytes(Utils::ToLocal_DirectHandle_WasmModuleObject(object)),
        );
        let isolate = (*this).isolate_;
        if Isolate::has_exception(isolate) {
            return v8_Nothing_135_9b137();
        }
        let mut id: u32 = 0;
        if Maybe::<u32>::v8_To_T_const_78c1d(&raw const transfer_id, &raw mut id) {
            Self::WriteTag(this, serialization_tag::kWasmModuleTransfer);
            Self::WriteVarint_u32(this, id);
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteWasmMemory(this: *mut Self, object: DirectHandle<WasmMemoryObject>) -> Maybe<bool> {
        let shared_ab = WasmMemoryObject::GetArrayBuffer((*this).isolate_, object);
        if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            shared_ab.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            return Self::ThrowDataCloneError_DirectHandle_Object(
                this,
                message_template::kDataCloneError,
                DirectHandle::<Object>::new_T_669::<WasmMemoryObject>(object),
            );
        }
        Self::WriteTag(this, serialization_tag::kWasmMemoryTransfer);
        Self::WriteZigZag_i32(
            this,
            WasmMemoryObject::maximum_pages(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        Self::WriteByte(
            this,
            if WasmMemoryObject::is_memory64(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                1i32
            } else {
                0i32
            } as u8,
        );
        Self::WriteJSReceiver(this, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(shared_ab))
    }

    pub unsafe fn WriteSharedObject(this: *mut Self, object: DirectHandle<HeapObject>) -> Maybe<bool> {
        if (*this).delegate_.is_null() || !Isolate::has_shared_space((*this).isolate_) {
            return Self::ThrowDataCloneError_DirectHandle_Object(
                this,
                message_template::kDataCloneError,
                DirectHandle::<Object>::new_T_669::<HeapObject>(object),
            );
        }
        // The first time a shared object is serialized, a new conveyor is made. This
        // conveyor is used for every shared object in this serialization and
        // subsequent deserialization sessions. The embedder owns the lifetime of the
        // conveyor.
        if (*this).shared_object_conveyor_.is_null() {
            let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
            rt::local!(v8_conveyor, SharedValueConveyor);
            SharedValueConveyor::ctor(v8_conveyor, v8_isolate);
            let _v8_conveyor = rt::guard(v8_conveyor);
            (*this).shared_object_conveyor_ = (*v8_conveyor).private_.get();
            if !((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable)).AdoptSharedValueConveyor)(
                (*this).delegate_,
                v8_isolate,
                v8_conveyor,
            ) {
                (*this).shared_object_conveyor_ = std::ptr::null_mut::<SharedObjectConveyorHandles>();
                let isolate = (*this).isolate_;
                if Isolate::has_exception(isolate) {
                    return v8_Nothing_135_9b137();
                }
                return v8_Nothing_135_9b137();
            }
        }
        Self::WriteTag(this, serialization_tag::kSharedObject);
        Self::WriteVarint_u32(
            this,
            SharedObjectConveyorHandles::Persist(
                (*this).shared_object_conveyor_,
                object.internal_op_deref_const_e170f(),
            ),
        );
        Self::ThrowIfOutOfMemory(this)
    }

    pub unsafe fn WriteHostObject(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        Self::WriteTag(this, serialization_tag::kHostObject);
        if (*this).delegate_.is_null() {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_JSFunction_MessageTemplate_T_1052::<JSObject>(
                        Isolate::factory((*this).isolate_),
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function((*this).isolate_)),
                        message_template::kDataCloneError,
                        object,
                    )
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return v8_Nothing_135_9b137();
        }
        let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
        ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable)).WriteHostObject)(
            (*this).delegate_,
            v8_isolate,
            rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(object)),
        );
        let isolate = (*this).isolate_;
        if Isolate::has_exception(isolate) {
            return v8_Nothing_135_9b137();
        }
        Self::ThrowIfOutOfMemory(this)
    }

    /// Reads the specified keys from the object and writes key-value pairs to the
    /// buffer. Returns the number of keys actually written, which may be smaller
    /// if some keys are not own properties when accessed.
    pub unsafe fn WriteJSObjectPropertiesSlow(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        keys: DirectHandle<FixedArray>,
    ) -> Maybe<u32> {
        let mut properties_written: u32 = 0;
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..length {
            let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                (*this).isolate_,
            );
            rt::local!(lookup_key, PropertyKey);
            PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, (*this).isolate_, key);
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                (*this).isolate_,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                *lookup_key,
                LookupIterator::OWN,
            );
            let mut value = DirectHandle::<Object>::new();
            if !Object::GetProperty(it, false).internal_ToHandle_T_const_35_257d1(&raw mut value) {
                return v8_Nothing_135_f3b17();
            }
            // If the property is no longer found, do not serialize it.
            // This could happen if a getter deleted the property.
            if !LookupIterator::IsFound(it) {
                continue;
            }
            if !Self::WriteObject(this, key).FromMaybe(&false) || !Self::WriteObject(this, value).FromMaybe(&false) {
                return v8_Nothing_135_f3b17();
            }
            properties_written = properties_written.wrapping_add(1);
        }
        v8_Just_T_140_d378b::<u32>(properties_written)
    }

    pub unsafe fn IsHostObject(this: *mut Self, js_object: DirectHandle<JSObject>) -> Maybe<bool> {
        if !(*this).has_custom_host_objects_ {
            return v8_Just_T_148_b0ff5::<bool>(
                JSObject::GetEmbedderFieldCount_Tagged_Map(HeapObject::map(
                    js_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                )) != 0,
            );
        }
        let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
        let result: Maybe<bool> = ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable))
            .IsHostObject)(
            (*this).delegate_,
            v8_isolate,
            rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(js_object)),
        );
        let isolate = (*this).isolate_;
        if Isolate::has_exception(isolate) {
            return v8_Nothing_135_9b137();
        }
        if (*this).out_of_memory_ {
            return Self::ThrowIfOutOfMemory(this);
        }
        result
    }

    pub unsafe fn ThrowIfOutOfMemory(this: *mut Self) -> Maybe<bool> {
        if (*this).out_of_memory_ {
            return Self::ThrowDataCloneError(this, message_template::kDataCloneErrorOutOfMemory);
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Asks the delegate to handle an error that occurred during data cloning, by
    /// throwing an exception appropriate for the host.
    #[inline(never)]
    pub unsafe fn ThrowDataCloneError(this: *mut Self, template_index: MessageTemplate) -> Maybe<bool> {
        Self::ThrowDataCloneError_DirectHandle_Object(this, template_index, DirectHandle::<Object>::new())
    }

    #[inline(never)]
    pub unsafe fn ThrowDataCloneError_DirectHandle_Object(
        this: *mut Self,
        index: MessageTemplate,
        arg0: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let message: DirectHandle<String_> = {
            let mut t_1 = rt::room!([DirectHandle<Object>; 1]);
            MessageFormatter::Format(
                (*this).isolate_,
                index,
                if arg0.is_null() {
                    base_Vector_d161b::<DirectHandle<Object>>::new()
                } else {
                    t_1 = [arg0];
                    VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                        __begin_: &raw const t_1 as *const DirectHandle<Object>,
                        __size_: 1,
                    })
                },
            )
        };
        if !(*this).delegate_.is_null() {
            ((**((*this).delegate_ as *const *const ValueSerializer_Delegate_vtable)).ThrowDataCloneError)(
                (*this).delegate_,
                rt::same_bytes(Utils::ToLocal_DirectHandle_String_(message)),
            );
        } else {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                        Isolate::factory((*this).isolate_),
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function((*this).isolate_)),
                        message,
                        DirectHandle::<Object>::new(),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        v8_Nothing_135_9b137()
    }
}

impl ValueDeserializer {
    pub unsafe fn ctor_Vector_const_u8(
        this: *mut Self,
        isolate: *mut Isolate,
        data: base_Vector_d161b<u8>,
        delegate: *mut ValueDeserializer_Delegate,
    ) {
        (*this).isolate_ = isolate;
        (*this).delegate_ = delegate;
        (*this).position_ = data.begin();
        (*this).end_ = data.end();
        (*this).version_ = 0;
        (*this).next_id_ = 0;
        (*this).version_13_broken_data_mode_ = false;
        (*this).suppress_deserialization_errors_ = false;
        (*this).id_map_ =
            Handle::<FixedArray>::new_T_172::<ReadOnly<FixedArray>>(GlobalHandles::Create_ReadOnly_FixedArray(
                Isolate::global_handles(isolate),
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array(),
            ));
        (*this).array_buffer_transfer_map_ = MaybeHandle::<SimpleNumberDictionary>::new();
        (*this).shared_object_conveyor_ = std::ptr::null::<SharedObjectConveyorHandles>();
        (*this).shared_immutable_backing_stores_ = __Cr_vector_shared_ptr_BackingStore_ac584::new();
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: *const u8, size: usize) {
        (*this).isolate_ = isolate;
        (*this).delegate_ = std::ptr::null_mut::<ValueDeserializer_Delegate>();
        (*this).position_ = data;
        (*this).end_ = data.add(size);
        (*this).version_ = 0;
        (*this).next_id_ = 0;
        (*this).version_13_broken_data_mode_ = false;
        (*this).suppress_deserialization_errors_ = false;
        (*this).id_map_ =
            Handle::<FixedArray>::new_T_172::<ReadOnly<FixedArray>>(GlobalHandles::Create_ReadOnly_FixedArray(
                Isolate::global_handles(isolate),
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array(),
            ));
        (*this).array_buffer_transfer_map_ = MaybeHandle::<SimpleNumberDictionary>::new();
        (*this).shared_object_conveyor_ = std::ptr::null::<SharedObjectConveyorHandles>();
        (*this).shared_immutable_backing_stores_ = __Cr_vector_shared_ptr_BackingStore_ac584::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        GlobalHandles::Destroy((*this).id_map_.base.location());
        let mut transfer_map_handle = Handle::<Object>::new();
        if (*this).array_buffer_transfer_map_.internal_ToHandle_T_const_64_87d7b::<Object>(&raw mut transfer_map_handle)
        {
            GlobalHandles::Destroy(transfer_map_handle.base.location());
        }
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_dtor_9a447(&raw mut (*this).shared_immutable_backing_stores_);
    }

    /// Runs version detection logic, which may fail if the format is invalid.
    pub unsafe fn ReadHeader(this: *mut Self) -> Maybe<bool> {
        if (*this).position_ < (*this).end_ && *(*this).position_ == serialization_tag::kVersion {
            Maybe::<u8>::v8_ToChecked_const_dd023(&Self::ReadTag(this));
            if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarintLoop_u32(this), &raw mut (*this).version_)
                || (*this).version_ > kLatestVersion
            {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError(
                            Isolate::factory((*this).isolate_),
                            message_template::kDataCloneDeserializationVersionError,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Reading the wire format.
    pub unsafe fn PeekTag(this: *const Self) -> Maybe<u8> {
        let mut peek_position = (*this).position_;
        let mut tag: SerializationTag = 0;
        loop {
            if peek_position >= (*this).end_ {
                return v8_Nothing_135_2a129();
            }
            tag = *peek_position;
            peek_position = peek_position.add(1);
            if tag != serialization_tag::kPadding {
                break;
            }
        }
        v8_Just_T_140_d378b::<SerializationTag>(tag)
    }

    pub unsafe fn ConsumeTag(this: *mut Self, peeked_tag: SerializationTag) {
        Maybe::<u8>::v8_ToChecked_const_dd023(&Self::ReadTag(this));
    }

    pub unsafe fn ReadTag(this: *mut Self) -> Maybe<u8> {
        let mut tag: SerializationTag = 0;
        loop {
            if (*this).position_ >= (*this).end_ {
                return v8_Nothing_135_2a129();
            }
            tag = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if tag != serialization_tag::kPadding {
                break;
            }
        }
        v8_Just_T_140_d378b::<SerializationTag>(tag)
    }

    #[inline(always)]
    pub unsafe fn ReadVarint_u8(this: *mut Self) -> Maybe<u8> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<u8>() > 4 {
            return Self::ReadVarintLoop_u8(this);
        }
        let max_read_position = (*this).position_.add(size_of::<u8>()).add(1);
        if max_read_position >= (*this).end_ {
            return Self::ReadVarintLoop_u8(this);
        }
        let mut value: u8 = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than ReadVarintLoop.
        if 0 < size_of::<u8>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= byte;
                return v8_Just_T_140_d378b::<u8>(value);
            } else {
                value |= byte & 0x7F;
            }
        }
        if 7 < size_of::<u8>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= byte << 7;
                return v8_Just_T_140_d378b::<u8>(value);
            } else {
                value |= (byte & 0x7F) << 7;
            }
        }
        if 14 < size_of::<u8>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 14) as u8;
                return v8_Just_T_140_d378b::<u8>(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 14) as u8;
            }
        }
        if 21 < size_of::<u8>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 21) as u8;
                return v8_Just_T_140_d378b::<u8>(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 21) as u8;
            }
        }
        if 28 < size_of::<u8>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= ((byte as i32) << 28) as u8;
                return v8_Just_T_140_d378b::<u8>(value);
            } else {
                value |= (((byte & 0x7F) as i32) << 28) as u8;
            }
        }
        v8_Just_T_140_d378b::<u8>(value)
    }

    #[inline(always)]
    pub unsafe fn ReadVarint_u32(this: *mut Self) -> Maybe<u32> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<u32>() > 4 {
            return Self::ReadVarintLoop_u32(this);
        }
        let max_read_position = (*this).position_.add(size_of::<u32>()).add(1);
        if max_read_position >= (*this).end_ {
            return Self::ReadVarintLoop_u32(this);
        }
        let mut value: u32 = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than ReadVarintLoop.
        if 0 < size_of::<u32>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= byte as u32;
                return v8_Just_T_140_d378b::<u32>(value);
            } else {
                value |= (byte & 0x7F) as u32;
            }
        }
        if 7 < size_of::<u32>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 7;
                return v8_Just_T_140_d378b::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 7;
            }
        }
        if 14 < size_of::<u32>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 14;
                return v8_Just_T_140_d378b::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 14;
            }
        }
        if 21 < size_of::<u32>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 21;
                return v8_Just_T_140_d378b::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 21;
            }
        }
        if 28 < size_of::<u32>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as u32) << 28;
                return v8_Just_T_140_d378b::<u32>(value);
            } else {
                value |= ((byte & 0x7F) as u32) << 28;
            }
        }
        v8_Just_T_140_d378b::<u32>(value)
    }

    #[inline(always)]
    pub unsafe fn ReadVarint_usize(this: *mut Self) -> Maybe<usize> {
        // Reads an unsigned integer as a base-128 varint.
        // The number is written, 7 bits at a time, from the least significant to the
        // most significant 7 bits. Each byte, except the last, has the MSB set.
        // If the varint is larger than T, any more significant bits are discarded.
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        if size_of::<usize>() > 4 {
            return Self::ReadVarintLoop_usize(this);
        }
        let max_read_position = (*this).position_.add(size_of::<usize>()).add(1);
        if max_read_position >= (*this).end_ {
            return Self::ReadVarintLoop_usize(this);
        }
        let mut value: usize = 0;
        // Manually unroll the loop to achieve the best measured performance.
        // This is ~15% faster than ReadVarintLoop.
        if 0 < size_of::<usize>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= byte as usize;
                return v8_Just_T_140_d378b::<usize>(value);
            } else {
                value |= (byte & 0x7F) as usize;
            }
        }
        if 7 < size_of::<usize>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 7;
                return v8_Just_T_140_d378b::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 7;
            }
        }
        if 14 < size_of::<usize>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 14;
                return v8_Just_T_140_d378b::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 14;
            }
        }
        if 21 < size_of::<usize>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 21;
                return v8_Just_T_140_d378b::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 21;
            }
        }
        if 28 < size_of::<usize>() * 8 {
            let byte = *(*this).position_;
            (*this).position_ = (*this).position_.add(1);
            if byte < 0x80 {
                value |= (byte as usize) << 28;
                return v8_Just_T_140_d378b::<usize>(value);
            } else {
                value |= ((byte & 0x7F) as usize) << 28;
            }
        }
        v8_Just_T_140_d378b::<usize>(value)
    }

    #[inline(never)]
    pub unsafe fn ReadVarintLoop_u8(this: *mut Self) -> Maybe<u8> {
        let mut value: u8 = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if (*this).position_ >= (*this).end_ {
                return v8_Nothing_135_2a129();
            }
            let byte = *(*this).position_;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<u8>() * 8 {
                value |= ((byte & 0x7F) as i32).wrapping_shl(shift) as u8;
                shift = shift.wrapping_add(7);
            } else {
                return v8_Just_T_140_d378b::<u8>(value);
            }
            (*this).position_ = (*this).position_.add(1);
            if !has_another_byte {
                break;
            }
        }
        v8_Just_T_140_d378b::<u8>(value)
    }

    #[inline(never)]
    pub unsafe fn ReadVarintLoop_u32(this: *mut Self) -> Maybe<u32> {
        let mut value: u32 = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if (*this).position_ >= (*this).end_ {
                return v8_Nothing_135_f3b17();
            }
            let byte = *(*this).position_;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<u32>() * 8 {
                value |= ((byte & 0x7F) as u32).wrapping_shl(shift);
                shift = shift.wrapping_add(7);
            } else {
                return v8_Just_T_140_d378b::<u32>(value);
            }
            (*this).position_ = (*this).position_.add(1);
            if !has_another_byte {
                break;
            }
        }
        v8_Just_T_140_d378b::<u32>(value)
    }

    #[inline(never)]
    pub unsafe fn ReadVarintLoop_usize(this: *mut Self) -> Maybe<usize> {
        let mut value: usize = 0;
        let mut shift: u32 = 0;
        let mut has_another_byte = false;
        loop {
            if (*this).position_ >= (*this).end_ {
                return v8_Nothing_135_11e2f();
            }
            let byte = *(*this).position_;
            has_another_byte = (byte & 0x80) != 0;
            if (shift as usize) < size_of::<usize>() * 8 {
                value |= ((byte & 0x7F) as usize).wrapping_shl(shift);
                shift = shift.wrapping_add(7);
            } else {
                return v8_Just_T_140_d378b::<usize>(value);
            }
            (*this).position_ = (*this).position_.add(1);
            if !has_another_byte {
                break;
            }
        }
        v8_Just_T_140_d378b::<usize>(value)
    }

    pub unsafe fn ReadZigZag_i32(this: *mut Self) -> Maybe<i32> {
        // Writes a signed integer as a varint using ZigZag encoding (i.e. 0 is
        // encoded as 0, -1 as 1, 1 as 2, -2 as 3, and so on).
        // See also https://developers.google.com/protocol-buffers/docs/encoding
        let mut unsigned_value: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut unsigned_value) {
            return v8_Nothing_135_38e2d();
        }
        v8_Just_T_148_b0ff5::<i32>((unsigned_value >> 1) as i32 ^ ((unsigned_value & 1) as i32).wrapping_neg())
    }

    pub unsafe fn ReadDouble(this: *mut Self) -> Maybe<f64> {
        // Warning: this uses host endianness.
        if size_of::<f64>() > rt::ptr_diff((*this).end_, (*this).position_) as u32 as usize {
            return Nothing_f64();
        }
        let mut value: f64 = ((*this).position_ as *const f64).read_unaligned();
        (*this).position_ = (*this).position_.add(size_of::<f64>());
        if isnan_f64(value) {
            value = f64::NAN;
        }
        v8_Just_T_140_d378b::<f64>(value)
    }

    pub unsafe fn ReadRawBytes(this: *mut Self, size: usize) -> Maybe<base_Vector_d161b<u8>> {
        if size > rt::ptr_diff((*this).end_, (*this).position_) as usize {
            return v8_Nothing_135_32b19::<u8>();
        }
        let start = (*this).position_;
        (*this).position_ = (*this).position_.add(size);
        v8_Just_T_148_b0ff5::<base_Vector_d161b<u8>>(base_Vector_d161b::<u8>::new_T_usize(start, size))
    }

    pub unsafe fn ReadRawTwoBytes(this: *mut Self, size: usize) -> Maybe<base_Vector_d161b<u16>> {
        if !IsAligned_usize_i32((*this).position_ as usize, 2)
            || size > rt::ptr_diff((*this).end_, (*this).position_) as usize
            || size % size_of::<u16>() != 0
        {
            return v8_Nothing_135_32b19::<u16>();
        }
        let start = (*this).position_ as *const u16;
        (*this).position_ = (*this).position_.add(size);
        v8_Just_T_148_b0ff5::<base_Vector_d161b<u16>>(base_Vector_d161b::<u16>::new_T_usize(
            start,
            size / size_of::<u16>(),
        ))
    }

    pub unsafe fn ReadByte(this: *mut Self, value: *mut u8) -> bool {
        if (rt::ptr_diff((*this).end_, (*this).position_) as usize) < size_of::<u8>() {
            return false;
        }
        *value = *(*this).position_;
        (*this).position_ = (*this).position_.add(1);
        true
    }

    /// Publicly exposed wire format writing methods.
    /// These are intended for use within the delegate's WriteHostObject method.
    pub unsafe fn ReadUint32(this: *mut Self, value: *mut u32) -> bool {
        Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), value)
    }

    pub unsafe fn ReadUint64(this: *mut Self, value: *mut usize) -> bool {
        Maybe::<usize>::v8_To_T_const_78c1d(&Self::ReadVarint_usize(this), value)
    }

    /// Read value as uint64_t and check that it fits into size_t.
    pub unsafe fn ReadSizeT(this: *mut Self, value: *mut usize) -> bool {
        let mut value64: usize = 0;
        if !Maybe::<usize>::v8_To_T_const_78c1d(&Self::ReadVarint_usize(this), &raw mut value64) || value64 > usize::MAX
        {
            return false;
        }
        *value = value64;
        true
    }

    pub unsafe fn ReadDouble_f64_ptr(this: *mut Self, value: *mut f64) -> bool {
        Maybe::<f64>::v8_To_T_const_78c1d(&Self::ReadDouble(this), value)
    }

    pub unsafe fn ReadRawBytes_void_ptr_ptr(this: *mut Self, length: usize, data: *mut *const rt::c_void) -> bool {
        if length > rt::ptr_diff((*this).end_, (*this).position_) as usize {
            return false;
        }
        *data = (*this).position_ as *const rt::c_void;
        (*this).position_ = (*this).position_.add(length);
        true
    }

    /// Accepts the array buffer corresponding to the one passed previously to
    /// ValueSerializer::TransferArrayBuffer.
    pub unsafe fn TransferArrayBuffer(this: *mut Self, transfer_id: u32, array_buffer: DirectHandle<JSArrayBuffer>) {
        if (*this).array_buffer_transfer_map_.base.is_null() {
            (*this).array_buffer_transfer_map_ = MaybeHandle::<SimpleNumberDictionary>::new_T_39::<SimpleNumberDictionary>(GlobalHandles::internal_Create_T_19_50ebd::<SimpleNumberDictionary>(Isolate::global_handles((*this).isolate_), HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__8284c((*this).isolate_, 0, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY).internal_op_deref_const_a21ff()));
        }
        let dictionary = (*this).array_buffer_transfer_map_.ToHandleChecked();
        let new_dictionary =
            DirectHandle::<SimpleNumberDictionary>::internal_new_T_674_f08ef(SimpleNumberDictionary::Set(
                (*this).isolate_,
                dictionary,
                transfer_id,
                DirectHandle::<Object>::new_T_669::<JSArrayBuffer>(array_buffer),
            ));
        if !new_dictionary.is_identical_to::<SimpleNumberDictionary>(dictionary) {
            GlobalHandles::Destroy(dictionary.base.location());
            (*this).array_buffer_transfer_map_ =
                MaybeHandle::<SimpleNumberDictionary>::new_T_39::<SimpleNumberDictionary>(
                    GlobalHandles::internal_Create_T_19_50ebd::<SimpleNumberDictionary>(
                        Isolate::global_handles((*this).isolate_),
                        new_dictionary.internal_op_deref_const_6bcd5(),
                    ),
                );
        }
    }

    /// Deserializes a V8 object from the buffer.
    pub unsafe fn ReadObjectWrapper(this: *mut Self) -> MaybeDirectHandle<Object> {
        // We had a bug which produced invalid version 13 data (see
        // crbug.com/1284506). This compatibility mode tries to first read the data
        // normally, and if it fails, and the version is 13, tries to read the broken
        // format.
        let original_position = (*this).position_;
        (*this).suppress_deserialization_errors_ = true;
        let mut result = Self::ReadObject(this);
        // The deserialization code doesn't throw errors for invalid data. It throws
        // errors for stack overflows, though, and in that case we won't retry.
        if result.is_null() && (*this).version_ == 13 && !Isolate::has_exception((*this).isolate_) {
            (*this).version_13_broken_data_mode_ = true;
            (*this).position_ = original_position;
            result = Self::ReadObject(this);
        }
        if result.is_null() && !Isolate::has_exception((*this).isolate_) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError(
                        Isolate::factory((*this).isolate_),
                        message_template::kDataCloneDeserializationError,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        result
    }

    pub unsafe fn ReadObject(this: *mut Self) -> MaybeDirectHandle<Object> {
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, (*this).isolate_);
        let _no_js = rt::guard(no_js);
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<Object>::new();
        }
        let mut result = Self::ReadObjectInternal(this);
        // ArrayBufferView is special in that it consumes the value before it, even
        // after format version 0.
        let mut object = DirectHandle::<Object>::new();
        let mut tag: SerializationTag = 0;
        if result.internal_ToHandle_T_const_282_87837(&raw mut object)
            && IsJSArrayBuffer(object.internal_op_deref_const_1a7e3())
            && Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag)
            && tag == serialization_tag::kArrayBufferView
        {
            Self::ConsumeTag(this, serialization_tag::kArrayBufferView);
            result = MaybeDirectHandle::<Object>::new_T_267::<JSArrayBufferView>(Self::ReadJSArrayBufferView(
                this,
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSArrayBuffer>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
            ));
        }
        if result.is_null() && !(*this).suppress_deserialization_errors_ && !Isolate::has_exception((*this).isolate_) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError(
                        Isolate::factory((*this).isolate_),
                        message_template::kDataCloneDeserializationError,
                    )
                    .internal_op_deref_const_a21ff()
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
    pub unsafe fn ReadObjectInternal(this: *mut Self) -> MaybeDirectHandle<Object> {
        let mut tag: SerializationTag = 0;
        if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadTag(this), &raw mut tag) {
            return MaybeDirectHandle::<Object>::new();
        }
        let on_1 = tag;
        match on_1 {
            serialization_tag::kVerifyObjectCount => {
                // Read the count and ignore it.
                if Self::ReadVarint_u32(this).v8_IsNothing_const_179c1() {
                    return MaybeDirectHandle::<Object>::new();
                }
                Self::ReadObject(this)
            }
            serialization_tag::kUndefined => MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
            serialization_tag::kNull => {
                MaybeDirectHandle::<Object>::new_T_263::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                ))
            }
            serialization_tag::kTrue => {
                MaybeDirectHandle::<Object>::new_T_263::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                ))
            }
            serialization_tag::kFalse => {
                MaybeDirectHandle::<Object>::new_T_263::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                ))
            }
            serialization_tag::kInt32 => {
                let number = Self::ReadZigZag_i32(this);
                if number.v8_IsNothing_const_179c1() {
                    return MaybeDirectHandle::<Object>::new();
                }
                MaybeDirectHandle::<Object>::new_T_263::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                        Maybe::<i32>::v8_FromJust_const_fc48b(&raw const number),
                    ),
                )
            }
            serialization_tag::kUint32 => {
                let number = Self::ReadVarint_u32(this);
                if number.v8_IsNothing_const_179c1() {
                    return MaybeDirectHandle::<Object>::new();
                }
                MaybeDirectHandle::<Object>::new_T_263::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromUint::<0>(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                        Maybe::<u32>::v8_FromJust_const_fc48b(&raw const number),
                    ),
                )
            }
            serialization_tag::kDouble => {
                let number = Self::ReadDouble(this);
                if number.v8_IsNothing_const_179c1() {
                    return MaybeDirectHandle::<Object>::new();
                }
                MaybeDirectHandle::<Object>::new_T_263::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                        Maybe::<f64>::v8_FromJust_const_fc48b(&raw const number),
                    ),
                )
            }
            serialization_tag::kBigInt => MaybeDirectHandle::<Object>::new_T_267::<BigInt>(Self::ReadBigInt(this)),
            serialization_tag::kUtf8String => {
                MaybeDirectHandle::<Object>::new_T_267::<String_>(Self::ReadUtf8String(this, allocation_type::kYoung))
            }
            serialization_tag::kOneByteString => MaybeDirectHandle::<Object>::new_T_267::<String_>(
                Self::ReadOneByteString(this, allocation_type::kYoung),
            ),
            serialization_tag::kTwoByteString => MaybeDirectHandle::<Object>::new_T_267::<String_>(
                Self::ReadTwoByteString(this, allocation_type::kYoung),
            ),
            serialization_tag::kObjectReference => {
                let mut id: u32 = 0;
                if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut id) {
                    return MaybeDirectHandle::<Object>::new();
                }
                MaybeDirectHandle::<Object>::new_T_267::<JSReceiver>(Self::GetObjectWithID(this, id))
            }
            serialization_tag::kBeginJSObject => {
                MaybeDirectHandle::<Object>::new_T_267::<JSObject>(Self::ReadJSObject(this))
            }
            serialization_tag::kBeginSparseJSArray => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArray>(Self::ReadSparseJSArray(this))
            }
            serialization_tag::kBeginDenseJSArray => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArray>(Self::ReadDenseJSArray(this))
            }
            serialization_tag::kDate => MaybeDirectHandle::<Object>::new_T_267::<JSDate>(Self::ReadJSDate(this)),
            serialization_tag::kTrueObject
            | serialization_tag::kFalseObject
            | serialization_tag::kNumberObject
            | serialization_tag::kBigIntObject
            | serialization_tag::kStringObject => {
                MaybeDirectHandle::<Object>::new_T_267::<JSPrimitiveWrapper>(Self::ReadJSPrimitiveWrapper(this, tag))
            }
            serialization_tag::kRegExp => MaybeDirectHandle::<Object>::new_T_267::<JSRegExp>(Self::ReadJSRegExp(this)),
            serialization_tag::kBeginJSMap => MaybeDirectHandle::<Object>::new_T_267::<JSMap>(Self::ReadJSMap(this)),
            serialization_tag::kBeginJSSet => MaybeDirectHandle::<Object>::new_T_267::<JSSet>(Self::ReadJSSet(this)),
            serialization_tag::kArrayBuffer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArrayBuffer>(Self::ReadJSArrayBuffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::kResizableArrayBuffer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArrayBuffer>(Self::ReadJSArrayBuffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::kImmutableArrayBuffer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArrayBuffer>(Self::ReadJSArrayBuffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
                    /* is_immutable */ true,
                ))
            }
            serialization_tag::kSharedImmutableArrayBuffer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArrayBuffer>(Self::ReadSharedImmutableJSArrayBuffer(this))
            }
            serialization_tag::kArrayBufferTransfer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArrayBuffer>(Self::ReadTransferredJSArrayBuffer(this))
            }
            serialization_tag::kSharedArrayBuffer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSArrayBuffer>(Self::ReadJSArrayBuffer(
                    this,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
                    /* is_immutable */ false,
                ))
            }
            serialization_tag::kError => Self::ReadJSError(this),
            serialization_tag::kWasmModuleTransfer => {
                MaybeDirectHandle::<Object>::new_T_267::<JSObject>(Self::ReadWasmModuleTransfer(this))
            }
            serialization_tag::kWasmMemoryTransfer => {
                MaybeDirectHandle::<Object>::new_T_267::<WasmMemoryObject>(Self::ReadWasmMemory(this))
            }
            serialization_tag::kHostObject => {
                MaybeDirectHandle::<Object>::new_T_267::<JSObject>(Self::ReadHostObject(this))
            }
            _ => {
                if on_1 == serialization_tag::kSharedObject {
                    if (*this).version_ >= 15 {
                        return MaybeDirectHandle::<Object>::new_T_267::<HeapObject>(Self::ReadSharedObject(this));
                    }
                }
                // Before there was an explicit tag for host objects, all unknown tags
                // were delegated to the host.
                if (*this).version_ < 13 {
                    (*this).position_ = (*this).position_.sub(1);
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(Self::ReadHostObject(this));
                }
                MaybeDirectHandle::<Object>::new()
            }
        }
    }

    /// Reads a string intended to be part of a more complicated object.
    /// Before v12, these are UTF-8 strings. After, they can be any encoding
    /// permissible for a string (with the relevant tag).
    pub unsafe fn ReadString(this: *mut Self) -> MaybeDirectHandle<String_> {
        if (*this).version_ < 12 {
            return Self::ReadUtf8String(this, allocation_type::kYoung);
        }
        let mut object = DirectHandle::<Object>::new();
        if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut object)
            || !IsString(object.internal_op_deref_const_1a7e3())
        {
            return MaybeDirectHandle::<String_>::new();
        }
        MaybeDirectHandle::<String_>::new_T_259::<String_>(internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
            object,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    /// Reading V8 objects of specific kinds.
    /// The tag is assumed to have already been read.
    pub unsafe fn ReadBigInt(this: *mut Self) -> MaybeDirectHandle<BigInt> {
        let mut bitfield: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut bitfield) {
            return MaybeDirectHandle::<BigInt>::new();
        }
        let bytelength = BigInt::DigitsByteLengthForBitfield(bitfield);
        let mut digits_storage = base_Vector_d161b::<u8>::new();
        if !Maybe::<base_Vector_d161b<u8>>::v8_To_T_const_14235(
            &Self::ReadRawBytes(this, bytelength),
            &raw mut digits_storage,
        ) {
            return MaybeDirectHandle::<BigInt>::new();
        }
        BigInt::FromSerializedDigits((*this).isolate_, bitfield, digits_storage)
    }

    pub unsafe fn ReadUtf8String(this: *mut Self, allocation: AllocationType) -> MaybeDirectHandle<String_> {
        let mut utf8_length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut utf8_length) {
            return MaybeDirectHandle::<String_>::new();
        }
        // utf8_length is checked in ReadRawBytes.
        let mut utf8_bytes = base_Vector_d161b::<u8>::new();
        if !Maybe::<base_Vector_d161b<u8>>::v8_To_T_const_14235(
            &Self::ReadRawBytes(this, utf8_length as usize),
            &raw mut utf8_bytes,
        ) {
            return MaybeDirectHandle::<String_>::new();
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(
            Factory::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
                Isolate::factory((*this).isolate_),
                utf8_bytes,
                utf8_variant::kLossyUtf8,
                allocation,
            ),
        )
    }

    pub unsafe fn ReadOneByteString(this: *mut Self, allocation: AllocationType) -> MaybeDirectHandle<String_> {
        let mut byte_length: u32 = 0;
        let mut bytes = base_Vector_d161b::<u8>::new();
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut byte_length) {
            return MaybeDirectHandle::<String_>::new();
        }
        // byte_length is checked in ReadRawBytes.
        if !Maybe::<base_Vector_d161b<u8>>::v8_To_T_const_14235(
            &Self::ReadRawBytes(this, byte_length as usize),
            &raw mut bytes,
        ) {
            return MaybeDirectHandle::<String_>::new();
        }
        MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(
            FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                bytes,
                allocation,
            ),
        )
    }

    pub unsafe fn ReadTwoByteString(this: *mut Self, allocation: AllocationType) -> MaybeDirectHandle<String_> {
        let mut byte_length: u32 = 0;
        let mut bytes = base_Vector_d161b::<u8>::new();
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut byte_length) {
            return MaybeDirectHandle::<String_>::new();
        }
        // byte_length is checked in ReadRawBytes.
        if byte_length as usize % size_of::<u16>() != 0
            || !Maybe::<base_Vector_d161b<u8>>::v8_To_T_const_14235(
                &Self::ReadRawBytes(this, byte_length as usize),
                &raw mut bytes,
            )
        {
            return MaybeDirectHandle::<String_>::new();
        }
        // Allocate an uninitialized string so that we can do a raw memcpy into the
        // string on the heap (regardless of alignment).
        if byte_length == 0 {
            return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut string = DirectHandle::<SeqTwoByteString>::new();
        if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            (byte_length as usize / size_of::<u16>()) as u32,
            allocation,
            AllocationHint::new(),
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut string)
        {
            return MaybeDirectHandle::<String_>::new();
        }
        // Copy the bytes directly into the new string.
        // Warning: this uses host endianness.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        rt::memcpy(
            SeqTwoByteString::GetChars(string.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc)
                as *mut rt::c_void,
            bytes.begin() as *const rt::c_void,
            bytes.size(),
        );
        MaybeDirectHandle::<String_>::new_T_259::<SeqTwoByteString>(string)
    }

    pub unsafe fn ReadJSObject(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSObject>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory((*this).isolate_),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function((*this).isolate_)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(object));
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &Self::ReadJSObjectProperties(this, object, serialization_tag::kEndJSObject, true),
            &raw mut num_properties,
        ) || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_num_properties)
            || num_properties != expected_num_properties
        {
            return MaybeDirectHandle::<JSObject>::new();
        }
        MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(
            HandleScope::internal_CloseAndEscape_T_254_693d5::<JSObject>(&raw mut scope, object),
        )
    }

    pub unsafe fn ReadSparseJSArray(this: *mut Self) -> MaybeDirectHandle<JSArray> {
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSArray>::new();
        }
        let mut length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut length) {
            return MaybeDirectHandle::<JSArray>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
            Isolate::factory((*this).isolate_),
            0,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        if JSArray::SetLength((*this).isolate_, array, length).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<JSArray>::new();
        }
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array));
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &Self::ReadJSObjectProperties(
                this,
                DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                serialization_tag::kEndSparseJSArray,
                false,
            ),
            &raw mut num_properties,
        ) || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_num_properties)
            || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_length)
            || num_properties != expected_num_properties
            || length != expected_length
        {
            return MaybeDirectHandle::<JSArray>::new();
        }
        MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(HandleScope::internal_CloseAndEscape_T_254_693d5::<JSArray>(
            &raw mut scope,
            array,
        ))
    }

    pub unsafe fn ReadDenseJSArray(this: *mut Self) -> MaybeDirectHandle<JSArray> {
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSArray>::new();
        }
        // We shouldn't permit an array larger than the biggest we can request from
        // V8. As an additional sanity check, since each entry will take at least one
        // byte to encode, if there are fewer bytes than that we can also fail fast.
        let mut length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut length)
            || length > FixedArray::kMaxLength
            || length as usize > rt::ptr_diff((*this).end_, (*this).position_) as usize
        {
            return MaybeDirectHandle::<JSArray>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray_ElementsKind(
            Isolate::factory((*this).isolate_),
            HOLEY_ELEMENTS,
            length,
            length,
            array_storage_allocation_mode::INITIALIZE_ARRAY_ELEMENTS_WITH_HOLE,
            allocation_type::kYoung,
        ));
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSArray>(array));
        let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                JSObject::elements(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let elements_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < length {
            'next: {
                let mut tag: SerializationTag = 0;
                if Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag)
                    && tag == serialization_tag::kTheHole
                {
                    Self::ConsumeTag(this, serialization_tag::kTheHole);
                    break 'next;
                }
                let mut element = DirectHandle::<Object>::new();
                if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut element) {
                    return MaybeDirectHandle::<JSArray>::new();
                }
                // Serialization versions less than 11 encode the hole the same as
                // undefined. For consistency with previous behavior, store these as the
                // hole. Past version 11, undefined means undefined.
                if (*this).version_ < 11 && IsUndefined(element.internal_op_deref_const_1a7e3()) {
                    break 'next;
                }
                // Safety check.
                if i >= elements_length {
                    return MaybeDirectHandle::<JSArray>::new();
                }
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    element.internal_op_deref_const_1a7e3(),
                    kDefaultMode,
                );
            }
            i = i.wrapping_add(1);
        }
        let mut num_properties: u32 = 0;
        let mut expected_num_properties: u32 = 0;
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(
            &Self::ReadJSObjectProperties(
                this,
                DirectHandle::<JSObject>::new_T_669::<JSArray>(array),
                serialization_tag::kEndDenseJSArray,
                false,
            ),
            &raw mut num_properties,
        ) || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_num_properties)
            || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_length)
            || num_properties != expected_num_properties
            || length != expected_length
        {
            return MaybeDirectHandle::<JSArray>::new();
        }
        MaybeDirectHandle::<JSArray>::new_T_259::<JSArray>(HandleScope::internal_CloseAndEscape_T_254_693d5::<JSArray>(
            &raw mut scope,
            array,
        ))
    }

    pub unsafe fn ReadJSDate(this: *mut Self) -> MaybeDirectHandle<JSDate> {
        let mut value = 0.0f64;
        if !Maybe::<f64>::v8_To_T_const_78c1d(&Self::ReadDouble(this), &raw mut value) {
            return MaybeDirectHandle::<JSDate>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut date = DirectHandle::<JSDate>::new();
        if !JSDate::New(
            (*this).isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::date_function((*this).isolate_)),
            DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSFunction>(Isolate::date_function(
                (*this).isolate_,
            )),
            value,
        )
        .internal_ToHandle_T_const_282_87837(&raw mut date)
        {
            return MaybeDirectHandle::<JSDate>::new();
        }
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSDate>(date));
        MaybeDirectHandle::<JSDate>::new_T_259::<JSDate>(date)
    }

    pub unsafe fn ReadJSPrimitiveWrapper(
        this: *mut Self,
        tag: SerializationTag,
    ) -> MaybeDirectHandle<JSPrimitiveWrapper> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let value: DirectHandle<JSPrimitiveWrapper>;
        match tag {
            serialization_tag::kTrueObject => {
                value = DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
                        Factory::NewJSObject(
                            Isolate::factory((*this).isolate_),
                            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::boolean_function(
                                (*this).isolate_,
                            )),
                            allocation_type::kYoung,
                            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                JSPrimitiveWrapper::set_value(
                    value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_d916f::<True>(
                        ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).true_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::kFalseObject => {
                value = DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
                        Factory::NewJSObject(
                            Isolate::factory((*this).isolate_),
                            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::boolean_function(
                                (*this).isolate_,
                            )),
                            allocation_type::kYoung,
                            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                JSPrimitiveWrapper::set_value(
                    value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_d916f::<False>(
                        ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).false_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::kNumberObject => {
                let mut number = 0.0f64;
                if !Maybe::<f64>::v8_To_T_const_78c1d(&Self::ReadDouble(this), &raw mut number) {
                    return MaybeDirectHandle::<JSPrimitiveWrapper>::new();
                }
                value = DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
                        Factory::NewJSObject(
                            Isolate::factory((*this).isolate_),
                            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::number_function(
                                (*this).isolate_,
                            )),
                            allocation_type::kYoung,
                            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                let number_object =
                    DirectHandle_Number::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                        number,
                    ));
                JSPrimitiveWrapper::set_value(
                    value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_ebd87::<
                        internal_Union_e13b5<Smi, HeapNumber>,
                    >(number_object.internal_op_deref_const_8c205()),
                    UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::kBigIntObject => {
                let mut bigint = DirectHandle::<BigInt>::new();
                if !Self::ReadBigInt(this).internal_ToHandle_T_const_282_87837(&raw mut bigint) {
                    return MaybeDirectHandle::<JSPrimitiveWrapper>::new();
                }
                value = DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
                        Factory::NewJSObject(
                            Isolate::factory((*this).isolate_),
                            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::bigint_function(
                                (*this).isolate_,
                            )),
                            allocation_type::kYoung,
                            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                JSPrimitiveWrapper::set_value(
                    value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<BigInt>(
                        bigint.internal_op_deref_const_6bcd5(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            serialization_tag::kStringObject => {
                let mut string = DirectHandle::<String_>::new();
                if !Self::ReadString(this).internal_ToHandle_T_const_282_87837(&raw mut string) {
                    return MaybeDirectHandle::<JSPrimitiveWrapper>::new();
                }
                value = DirectHandle::<JSPrimitiveWrapper>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<JSObject, JSPrimitiveWrapper>(
                        Factory::NewJSObject(
                            Isolate::factory((*this).isolate_),
                            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::string_function(
                                (*this).isolate_,
                            )),
                            allocation_type::kYoung,
                            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                JSPrimitiveWrapper::set_value(
                    value.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_T_674_97d97::<String_>(
                        string.internal_op_deref_const_6bcd5(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSPrimitiveWrapper>(value));
        MaybeDirectHandle::<JSPrimitiveWrapper>::new_T_259::<JSPrimitiveWrapper>(value)
    }

    pub unsafe fn ReadJSRegExp(this: *mut Self) -> MaybeDirectHandle<JSRegExp> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut pattern = DirectHandle::<String_>::new();
        let mut raw_flags: u32 = 0;
        let mut regexp = DirectHandle::<JSRegExp>::new();
        if !Self::ReadString(this).internal_ToHandle_T_const_282_87837(&raw mut pattern)
            || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut raw_flags)
        {
            return MaybeDirectHandle::<JSRegExp>::new();
        }
        // Ensure the deserialized flags are valid.
        let mut bad_flags_mask: u32 = u32::MAX << JSRegExp::kFlagCount;
        // kLinear is accepted only with the appropriate flag.
        if !(*v8_flags.p()).enable_experimental_regexp_engine.to_bool() {
            bad_flags_mask |= JSRegExp::kLinear;
        }
        if (raw_flags & bad_flags_mask) != 0
            || !RegExp::VerifyFlags(Flags::<i32, i32>::base_new_T_8f479(raw_flags as i32))
            || !JSRegExp::New(
                (*this).isolate_,
                pattern,
                Flags::<u32, u32>::base_new_T_8f479(raw_flags),
                JSRegExp::kNoBacktrackLimit,
            )
            .internal_ToHandle_T_const_282_87837(&raw mut regexp)
        {
            return MaybeDirectHandle::<JSRegExp>::new();
        }
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSRegExp>(regexp));
        MaybeDirectHandle::<JSRegExp>::new_T_259::<JSRegExp>(regexp)
    }
}

pub unsafe fn CanonicalizeCollectionKey(isolate: *mut Isolate, key: DirectHandle<Object>) -> DirectHandle<Object> {
    if IsString(key.internal_op_deref_const_1a7e3()) {
        // Deserialized strings are allocated as fresh SeqStrings, whereas
        // OrderedHashTable CSA lookups require string keys to be internalized
        // (compared by pointer equality).
        return DirectHandle::<Object>::new_T_669::<String_>(Factory::InternalizeString_String__DirectHandle_String_(
            Isolate::factory(isolate),
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(key, SourceLocation::CurrentIfDebug()),
        ));
    }
    rt::check!(
        !IsHeapNumber(key.internal_op_deref_const_1a7e3())
            || HeapNumber::value(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                    key.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug()
                )
                .op_arrow()
            ) != 0.0,
        V8_Fatal,
        c"!IsHeapNumber(*key) || Cast<HeapNumber>(*key)->value() != 0.0"
    );
    key
}

impl ValueDeserializer {
    pub unsafe fn ReadJSMap(this: *mut Self) -> MaybeDirectHandle<JSMap> {
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSMap>::new();
        }
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let map = Factory::NewJSMap(Isolate::factory((*this).isolate_));
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSMap>(map));
        // We can populate the table directly because:
        // 1) The resulting object is not observable until deserialization is over, so
        //    we do not need to deal with live iterators.
        // 2) We are populating the table from a serialized source JSMap table, so the
        //    keys are already valid/canonicalized (once strings are internalized) and
        //    do not contain duplicates.
        let mut length: u32 = 0;
        loop {
            let mut tag: SerializationTag = 0;
            if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag) {
                return MaybeDirectHandle::<JSMap>::new();
            }
            if tag == serialization_tag::kEndJSMap {
                Self::ConsumeTag(this, serialization_tag::kEndJSMap);
                break;
            }
            let _loop_scope = rt::scoped(HandleScope::new((*this).isolate_));
            let mut key = DirectHandle::<Object>::new();
            let mut value = DirectHandle::<Object>::new();
            if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut key)
                || !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut value)
            {
                return MaybeDirectHandle::<JSMap>::new();
            }
            key = CanonicalizeCollectionKey((*this).isolate_, key);
            let mut table = Handle::<OrderedHashMap>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashMap>(
                    JSCollection::table(
                        map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            if !OrderedHashMap::Add((*this).isolate_, table, key, value)
                .internal_ToHandle_T_const_64_1503d(&raw mut table)
            {
                return MaybeDirectHandle::<JSMap>::new();
            }
            JSCollection::set_table(
                map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollection,
                Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
                UPDATE_WRITE_BARRIER,
            );
            length = length.wrapping_add(2);
        }
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_length)
            || length != expected_length
        {
            return MaybeDirectHandle::<JSMap>::new();
        }
        MaybeDirectHandle::<JSMap>::new_T_259::<JSMap>(HandleScope::internal_CloseAndEscape_T_254_693d5::<JSMap>(
            &raw mut scope,
            map,
        ))
    }

    pub unsafe fn ReadJSSet(this: *mut Self) -> MaybeDirectHandle<JSSet> {
        // If we are at the end of the stack, abort. This function may recurse.
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSSet>::new();
        }
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let set = Factory::NewJSSet(Isolate::factory((*this).isolate_));
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSSet>(set));
        // We can populate the table directly because:
        // 1) The resulting object is not observable until deserialization is over, so
        //    we do not need to deal with live iterators.
        // 2) We are populating the table from a serialized source JSSet table, so the
        //    keys are already valid/canonicalized (once strings are internalized) and
        //    do not contain duplicates.
        let mut length: u32 = 0;
        loop {
            let mut tag: SerializationTag = 0;
            if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag) {
                return MaybeDirectHandle::<JSSet>::new();
            }
            if tag == serialization_tag::kEndJSSet {
                Self::ConsumeTag(this, serialization_tag::kEndJSSet);
                break;
            }
            let _loop_scope = rt::scoped(HandleScope::new((*this).isolate_));
            let mut key = DirectHandle::<Object>::new();
            if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut key) {
                return MaybeDirectHandle::<JSSet>::new();
            }
            key = CanonicalizeCollectionKey((*this).isolate_, key);
            let mut table = DirectHandle::<OrderedHashSet>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashSet>(
                    JSCollection::table(
                        set.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            if !OrderedHashSet::Add_DirectHandle((*this).isolate_, table, key)
                .internal_ToHandle_T_const_282_87837(&raw mut table)
            {
                return MaybeDirectHandle::<JSSet>::new();
            }
            JSCollection::set_table(
                set.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSCollection,
                Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
            length = length.wrapping_add(1);
        }
        let mut expected_length: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut expected_length)
            || length != expected_length
        {
            return MaybeDirectHandle::<JSSet>::new();
        }
        MaybeDirectHandle::<JSSet>::new_T_259::<JSSet>(HandleScope::internal_CloseAndEscape_T_254_693d5::<JSSet>(
            &raw mut scope,
            set,
        ))
    }

    pub unsafe fn ReadJSArrayBuffer(
        this: *mut Self,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_resizable: StrongAlias<ResizableFlagTag, bool>,
        is_immutable: bool,
    ) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
            let mut clone_id: u32 = 0;
            let mut sab_value = Local::<SharedArrayBuffer>::new();
            if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut clone_id)
                || (*this).delegate_.is_null()
                || !MaybeLocal::<SharedArrayBuffer>::v8_ToLocal_T_const_756_2b9e9(
                    &((**((*this).delegate_ as *const *const ValueDeserializer_Delegate_vtable))
                        .GetSharedArrayBufferFromId)(
                        (*this).delegate_,
                        (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
                        clone_id,
                    ),
                    &raw mut sab_value,
                )
            {
                let isolate = (*this).isolate_;
                if Isolate::has_exception(isolate) {
                    return MaybeDirectHandle::<JSArrayBuffer>::new_NullMaybeType(kNullMaybe);
                }
                return MaybeDirectHandle::<JSArrayBuffer>::new();
            }
            let mut array_buffer = Utils::OpenDirectHandle_SharedArrayBuffer_ptr(
                Local::<SharedArrayBuffer>::op_deref(&raw const sab_value),
                false,
            );
            Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(array_buffer));
            let mut backing_store =
                JSArrayBuffer::GetBackingStore(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _backing_store = rt::guard(&raw mut backing_store);
            if backing_store.__Cr_to_bool_const_8afed() && BackingStore::is_wasm_memory(backing_store.op_arrow()) {
                JSReceiver::SetIntegrityLevel(
                    (*this).isolate_,
                    DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(array_buffer),
                    FROZEN,
                    kDontThrow,
                )
                .Check();
                let mut resizable_subtag: u8 = 0;
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut resizable_subtag) {
                    return MaybeDirectHandle::<JSArrayBuffer>::new();
                }
                if resizable_subtag == wasm_memory_array_buffer_tag::kResizable {
                    JSArrayBuffer::set_is_resizable_by_js(
                        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true),
                    );
                    // GSABs don't use byte_length getter; avoid DCHECK from firing.
                    JSArrayBuffer::set_byte_length(
                        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        0,
                    );
                    let mut wasm_memory_obj = DirectHandle::<Object>::new();
                    if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut wasm_memory_obj) {
                        return MaybeDirectHandle::<JSArrayBuffer>::new();
                    }
                    if !IsWasmMemoryObject(wasm_memory_obj.internal_op_deref_const_1a7e3()) {
                        return MaybeDirectHandle::<JSArrayBuffer>::new();
                    }
                    // If this ArrayBuffer is the WasmMemoryObject's primary buffer,
                    // WasmMemoryObject::SetNewBuffer will also fix it up and set the link.
                    // If it is not the primary buffer (e.g. displaced by
                    // toFixedLengthBuffer()), we must fix up max_byte_length and establish
                    // the link to the WasmMemoryObject here.
                    WasmMemoryObject::FixUpResizableArrayBuffer(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmMemoryObject>(
                            wasm_memory_obj.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        array_buffer.internal_op_deref_const_6bcd5(),
                    );
                    Object::SetProperty_Isolate_ptr(
                        (*this).isolate_,
                        DirectHandle::<JSAny>::new_T_669::<JSArrayBuffer>(array_buffer),
                        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                            FactoryBase::<Factory>::internal_array_buffer_wasm_memory_symbol_5cf2d(Isolate::factory(
                                (*this).isolate_,
                            )
                                as *mut FactoryBase<Factory>),
                        ),
                        wasm_memory_obj,
                        store_origin::kMaybeKeyed,
                        v8_Nothing_135_f3b17(),
                    )
                    .Check();
                } else if resizable_subtag == wasm_memory_array_buffer_tag::kFixedLength {
                    let mut byte_length: usize = 0;
                    if !Maybe::<usize>::v8_To_T_const_78c1d(&Self::ReadVarint_usize(this), &raw mut byte_length) {
                        return MaybeDirectHandle::<JSArrayBuffer>::new();
                    }
                    if byte_length
                        > JSArrayBuffer::byte_length(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    {
                        return MaybeDirectHandle::<JSArrayBuffer>::new();
                    }
                    JSArrayBuffer::set_byte_length(
                        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        byte_length,
                    );
                    JSArrayBuffer::set_max_byte_length(
                        array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        byte_length,
                    );
                } else {
                    return MaybeDirectHandle::<JSArrayBuffer>::new();
                }
            }
            return MaybeDirectHandle::<JSArrayBuffer>::new_T_259::<JSArrayBuffer>(array_buffer);
        }
        let mut byte_length: usize = 0;
        if !Self::ReadSizeT(this, &raw mut byte_length) {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        let mut max_byte_length = byte_length;
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const is_resizable) {
            if !Self::ReadSizeT(this, &raw mut max_byte_length) {
                return MaybeDirectHandle::<JSArrayBuffer>::new();
            }
            if byte_length > max_byte_length {
                return MaybeDirectHandle::<JSArrayBuffer>::new();
            }
        }
        if byte_length > rt::ptr_diff((*this).end_, (*this).position_) as usize {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        let result = MaybeDirectHandle::<JSArrayBuffer>::internal_new_T_271_1b3f5(
            Factory::NewJSArrayBufferAndBackingStore_usize(
                Isolate::factory((*this).isolate_),
                byte_length,
                max_byte_length,
                StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
                if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const is_resizable) {
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true)
                } else {
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false)
                },
                allocation_type::kYoung,
            ),
        );
        let mut array_buffer = DirectHandle::<JSArrayBuffer>::new();
        if !result.internal_ToHandle_T_const_282_87837(&raw mut array_buffer) {
            return result;
        }
        if is_immutable {
            JSArrayBuffer::MakeImmutable(
                array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_,
            );
        }
        if byte_length > 0 {
            rt::memcpy(
                JSArrayBuffer::backing_store(array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).position_ as *const rt::c_void,
                byte_length,
            );
        }
        (*this).position_ = (*this).position_.add(byte_length);
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(array_buffer));
        MaybeDirectHandle::<JSArrayBuffer>::new_T_259::<JSArrayBuffer>(array_buffer)
    }

    pub unsafe fn ReadTransferredJSArrayBuffer(this: *mut Self) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut transfer_id: u32 = 0;
        let mut transfer_map = DirectHandle::<SimpleNumberDictionary>::new();
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut transfer_id)
            || !(*this).array_buffer_transfer_map_.internal_ToHandle_T_const_35_257d1(&raw mut transfer_map)
        {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        let index = HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::FindEntry::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57 },
        >(
            transfer_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
            (*this).isolate_,
            transfer_id,
        );
        if index.is_not_found() {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        let array_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArrayBuffer>(
                Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ValueAt::<
                    { SimpleNumberDictionary::kEntryValueIndex },
                    { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                    {
                        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                    },
                >(
                    transfer_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
                    index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(array_buffer));
        MaybeDirectHandle::<JSArrayBuffer>::new_T_259::<JSArrayBuffer>(array_buffer)
    }

    pub unsafe fn ReadSharedImmutableJSArrayBuffer(this: *mut Self) -> MaybeDirectHandle<JSArrayBuffer> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut backing_store_id: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut backing_store_id) {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        if backing_store_id as usize
            >= __Cr_vector_shared_ptr_BackingStore_ac584::size(&raw const (*this).shared_immutable_backing_stores_)
        {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        let mut backing_store = shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(
            *__Cr_vector_shared_ptr_BackingStore_ac584::op_index(
                &raw mut (*this).shared_immutable_backing_stores_,
                backing_store_id as usize,
            ),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if !backing_store.__Cr_to_bool_const_8afed() {
            return MaybeDirectHandle::<JSArrayBuffer>::new();
        }
        rt::check!(
            !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&BackingStore::is_resizable_by_js(
                backing_store.op_arrow()
            )),
            V8_Fatal,
            c"!backing_store->is_resizable_by_js()"
        );
        let array_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(Factory::NewJSArrayBuffer(
            Isolate::factory((*this).isolate_),
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
            allocation_type::kYoung,
        ));
        JSArrayBuffer::MakeImmutable(
            array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
        );
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(array_buffer));
        MaybeDirectHandle::<JSArrayBuffer>::new_T_259::<JSArrayBuffer>(array_buffer)
    }

    pub unsafe fn ReadJSArrayBufferView(
        this: *mut Self,
        buffer: DirectHandle<JSArrayBuffer>,
    ) -> MaybeDirectHandle<JSArrayBufferView> {
        let buffer_byte_length =
            JSArrayBuffer::GetByteLength(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut tag: u8 = 0;
        let mut byte_offset: usize = 0;
        let mut byte_length: usize = 0;
        let mut flags: u32 = 0;
        if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag)
            || !Self::ReadSizeT(this, &raw mut byte_offset)
            || !Self::ReadSizeT(this, &raw mut byte_length)
            || byte_offset > buffer_byte_length
            || byte_length > buffer_byte_length.wrapping_sub(byte_offset)
        {
            return MaybeDirectHandle::<JSArrayBufferView>::new();
        }
        let should_read_flags = (*this).version_ >= 14 || (*this).version_13_broken_data_mode_;
        if should_read_flags && !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut flags) {
            return MaybeDirectHandle::<JSArrayBufferView>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut external_array_type = kExternalInt8Array;
        let mut element_size: u32 = 0;
        match tag {
            array_buffer_view_tag::kDataView => {
                let mut is_length_tracking = false;
                let mut is_backed_by_rab = false;
                if !Self::ValidateJSArrayBufferViewFlags(
                    this,
                    buffer.internal_op_deref_const_6bcd5(),
                    flags,
                    &raw mut is_length_tracking,
                    &raw mut is_backed_by_rab,
                ) {
                    return MaybeDirectHandle::<JSArrayBufferView>::new();
                }
                let data_view = DirectHandle::<JSDataViewOrRabGsabDataView>::internal_new_T_674_f08ef(
                    Factory::NewJSDataViewOrRabGsabDataView(
                        Isolate::factory((*this).isolate_),
                        buffer,
                        byte_offset,
                        byte_length,
                        is_length_tracking,
                    ),
                );
                let _cmp = CmpEQImpl_bool_bool(
                    is_backed_by_rab,
                    JSArrayBufferView::is_backed_by_rab(
                        data_view.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"is_backed_by_rab == data_view->is_backed_by_rab()");
                let _cmp = CmpEQImpl_bool_bool(
                    is_length_tracking,
                    JSArrayBufferView::is_length_tracking(
                        data_view.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"is_length_tracking == data_view->is_length_tracking()");
                Self::AddObjectWithID(
                    this,
                    id,
                    DirectHandle::<JSReceiver>::new_T_669::<JSDataViewOrRabGsabDataView>(data_view),
                );
                return MaybeDirectHandle::<JSArrayBufferView>::new_T_259::<JSDataViewOrRabGsabDataView>(data_view);
            }
            array_buffer_view_tag::kUint8Array => {
                external_array_type = kExternalUint8Array;
                element_size = size_of::<u8>() as u32;
            }
            array_buffer_view_tag::kInt8Array => {
                external_array_type = kExternalInt8Array;
                element_size = size_of::<i8>() as u32;
            }
            array_buffer_view_tag::kUint16Array => {
                external_array_type = kExternalUint16Array;
                element_size = size_of::<u16>() as u32;
            }
            array_buffer_view_tag::kInt16Array => {
                external_array_type = kExternalInt16Array;
                element_size = size_of::<i16>() as u32;
            }
            array_buffer_view_tag::kUint32Array => {
                external_array_type = kExternalUint32Array;
                element_size = size_of::<u32>() as u32;
            }
            array_buffer_view_tag::kInt32Array => {
                external_array_type = kExternalInt32Array;
                element_size = size_of::<i32>() as u32;
            }
            array_buffer_view_tag::kBigUint64Array => {
                external_array_type = kExternalBigUint64Array;
                element_size = size_of::<usize>() as u32;
            }
            array_buffer_view_tag::kBigInt64Array => {
                external_array_type = kExternalBigInt64Array;
                element_size = size_of::<isize>() as u32;
            }
            array_buffer_view_tag::kUint8ClampedArray => {
                external_array_type = kExternalUint8ClampedArray;
                element_size = size_of::<u8>() as u32;
            }
            array_buffer_view_tag::kFloat32Array => {
                external_array_type = kExternalFloat32Array;
                element_size = size_of::<f32>() as u32;
            }
            array_buffer_view_tag::kFloat64Array => {
                external_array_type = kExternalFloat64Array;
                element_size = size_of::<f64>() as u32;
            }
            array_buffer_view_tag::kFloat16Array => {
                external_array_type = kExternalFloat16Array;
                element_size = size_of::<u16>() as u32;
            }
            _ => {}
        }
        if element_size == 0
            || rt::rem(byte_offset, element_size as usize) != 0
            || rt::rem(byte_length, element_size as usize) != 0
        {
            return MaybeDirectHandle::<JSArrayBufferView>::new();
        }
        let mut is_length_tracking = false;
        let mut is_backed_by_rab = false;
        if !Self::ValidateJSArrayBufferViewFlags(
            this,
            buffer.internal_op_deref_const_6bcd5(),
            flags,
            &raw mut is_length_tracking,
            &raw mut is_backed_by_rab,
        ) {
            return MaybeDirectHandle::<JSArrayBufferView>::new();
        }
        let typed_array = DirectHandle::<JSTypedArray>::internal_new_T_674_f08ef(Factory::NewJSTypedArray(
            Isolate::factory((*this).isolate_),
            external_array_type,
            buffer,
            byte_offset,
            rt::div(byte_length, element_size as usize),
            is_length_tracking,
        ));
        let _cmp = CmpEQImpl_bool_bool(
            is_length_tracking,
            JSArrayBufferView::is_length_tracking(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"is_length_tracking == typed_array->is_length_tracking()");
        let _cmp = CmpEQImpl_bool_bool(
            is_backed_by_rab,
            JSArrayBufferView::is_backed_by_rab(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"is_backed_by_rab == typed_array->is_backed_by_rab()");
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSTypedArray>(typed_array));
        MaybeDirectHandle::<JSArrayBufferView>::new_T_259::<JSTypedArray>(typed_array)
    }

    pub unsafe fn ValidateJSArrayBufferViewFlags(
        this: *mut Self,
        buffer: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
        serialized_flags: u32,
        is_length_tracking: *mut bool,
        is_backed_by_rab: *mut bool,
    ) -> bool {
        *is_length_tracking =
            BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(serialized_flags);
        *is_backed_by_rab =
            BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>(serialized_flags);
        // TODO(marja): When the version number is bumped the next time, check that
        // serialized_flags doesn't contain spurious 1-bits.

        if *is_backed_by_rab || *is_length_tracking {
            if !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                buffer.op_arrow(),
            )) {
                return false;
            }
            if *is_backed_by_rab
                && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow()))
            {
                return false;
            }
        }
        // The RAB-ness of the buffer and the TA's "is_backed_by_rab" need to be in
        // sync.
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(buffer.op_arrow()))
            && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(buffer.op_arrow()))
            && !*is_backed_by_rab
        {
            return false;
        }
        true
    }

    pub unsafe fn ReadJSError(this: *mut Self) -> MaybeDirectHandle<Object> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut tag: u8 = 0;
        if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
            return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
        }
        // Read error type constructor.
        let constructor: DirectHandle<JSFunction>;
        match tag {
            error_tag::kEvalErrorPrototype => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::eval_error_function(
                    (*this).isolate_,
                ));
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
                }
            }
            error_tag::kRangeErrorPrototype => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::range_error_function(
                    (*this).isolate_,
                ));
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
                }
            }
            error_tag::kReferenceErrorPrototype => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::reference_error_function(
                    (*this).isolate_,
                ));
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
                }
            }
            error_tag::kSyntaxErrorPrototype => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::syntax_error_function(
                    (*this).isolate_,
                ));
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
                }
            }
            error_tag::kTypeErrorPrototype => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::type_error_function(
                    (*this).isolate_,
                ));
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
                }
            }
            error_tag::kUriErrorPrototype => {
                constructor =
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::uri_error_function((*this).isolate_));
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                    return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
                }
            }
            _ => {
                // The default prototype in the deserialization side is Error.prototype,
                // so we don't have to do anything here.
                constructor =
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::error_function((*this).isolate_));
            }
        }
        // Check for message property.
        let mut message = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        if tag == error_tag::kMessage {
            let mut message_string = DirectHandle::<String_>::new();
            if !Self::ReadString(this).internal_ToHandle_T_const_282_87837(&raw mut message_string) {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            message = DirectHandle::<Object>::new_T_669::<String_>(message_string);
            if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
        }
        // Check for stack property.
        let mut stack = DirectHandle_Union_Undefined_String_::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        if tag == error_tag::kStack {
            let mut stack_string = DirectHandle::<String_>::new();
            if !Self::ReadString(this).internal_ToHandle_T_const_282_87837(&raw mut stack_string) {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            stack = DirectHandle_Union_Undefined_String_::new_T_669::<String_>(stack_string);
            if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
        }
        // Create error object before adding the cause property.
        let mut error = DirectHandle::<JSObject>::new();
        let no_caller = DirectHandle::<Object>::new();
        let undefined_options = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        );
        if !ErrorUtils::Construct_FrameSkipMode(
            (*this).isolate_,
            constructor,
            DirectHandle::<Object>::new_T_669::<JSFunction>(constructor),
            message,
            undefined_options,
            SKIP_NONE,
            no_caller,
            error_utils_stack_trace_collection::kDisabled,
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut error)
        {
            return MaybeDirectHandle::<Object>::new();
        }
        ErrorUtils::SetFormattedStack(
            (*this).isolate_,
            error,
            DirectHandle::<JSAny>::new_T_669::<internal_Union_e13b5<Undefined, String_>>(stack),
        );
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(error));
        // Add cause property if needed.
        if tag == error_tag::kCause {
            let mut cause = DirectHandle::<Object>::new();
            if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut cause) {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            let cause_string = DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_cause_string_76742(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
            if JSObject::SetOwnPropertyIgnoreAttributes(error, cause_string, cause, DONT_ENUM).is_null() {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
            if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadVarint_u8(this), &raw mut tag) {
                return MaybeDirectHandle::<Object>::new_T_267::<JSObject>(MaybeDirectHandle::<JSObject>::new());
            }
        }
        if tag != error_tag::kEnd {
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::<Object>::new_T_259::<JSObject>(error)
    }

    pub unsafe fn ReadWasmModuleTransfer(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        let mut transfer_id: u32 = 0;
        let mut module_value = Local::<Value>::new();
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut transfer_id)
            || (*this).delegate_.is_null()
            || !MaybeLocal::<crate::include::v8_wasm::WasmModuleObject>::v8_ToLocal_T_const_756_be117::<Value>(
                &((**((*this).delegate_ as *const *const ValueDeserializer_Delegate_vtable)).GetWasmModuleFromId)(
                    (*this).delegate_,
                    (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
                    transfer_id,
                ),
                &raw mut module_value,
            )
        {
            let isolate = (*this).isolate_;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<JSObject>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let module = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
            Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const module_value) as *const Data, false),
            SourceLocation::CurrentIfDebug(),
        );
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(module));
        MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(module)
    }

    pub unsafe fn ReadWasmMemory(this: *mut Self) -> MaybeDirectHandle<WasmMemoryObject> {
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut maximum_pages: i32 = 0;
        if !Maybe::<i32>::v8_To_T_const_78c1d(&Self::ReadZigZag_i32(this), &raw mut maximum_pages) {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        let mut memory64_byte: u8 = 0;
        if !Self::ReadByte(this, &raw mut memory64_byte) {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        if memory64_byte > 1 {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        let address_type: AddressType = if memory64_byte != 0 { address_type::kI64 } else { address_type::kI32 };
        // Validate maximum_pages.
        let max_supported_pages: usize =
            if address_type == address_type::kI64 { kSpecMaxMemory64Pages } else { kSpecMaxMemory32Pages };
        if maximum_pages != WasmMemoryObject::kNoMaximum
            && (maximum_pages < 0 || maximum_pages as usize > max_supported_pages)
        {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        // A shared JSArrayBuffer is required and can only be deserialized via a
        // delegate. Check this before allocating an incomplete WasmMemoryObject and
        // adding it to the ID map.
        if (*this).delegate_.is_null() {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        // To break a cycle on deserialization, we first allocate the
        // `WasmMemoryObject`, then read the `JSArrayBuffer`, then link the two.
        // backing store
        let result = WasmMemoryObject::New_MaybeDirectHandle_JSArrayBuffer(
            (*this).isolate_,
            MaybeDirectHandle::<JSArrayBuffer>::new(),
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
            maximum_pages,
            address_type,
            MaybeDirectHandle::<Map>::new(),
        );
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<WasmMemoryObject>(result));
        // Now read the AB.
        let mut buffer_object = DirectHandle::<Object>::new();
        if !Self::ReadObjectInternal(this).internal_ToHandle_T_const_282_87837(&raw mut buffer_object) {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        if !IsJSArrayBuffer(buffer_object.internal_op_deref_const_1a7e3()) {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        let buffer = internal_Cast_T_SourceLocation_520_cef79::<Object, JSArrayBuffer>(
            buffer_object,
            SourceLocation::CurrentIfDebug(),
        );
        if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_shared(
            buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            return MaybeDirectHandle::<WasmMemoryObject>::new();
        }
        // If the memory was grown in the meantime, the JSArrayBuffer we just read
        // might be stale. In that case, we don't link it to the WasmMemoryObject, so
        // the first access to the `buffer` property will create a fresh
        // JSArrayBuffer with the correct length.
        // We use GetByteLength() here because for resizable shared buffers,
        // byte_length() will trigger a DCHECK.
        let mut backing_store =
            JSArrayBuffer::GetBackingStore(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        // Update the managed backing store first.
        CppGCManaged::<BackingStore>::SetManagedObject::<{ TypeIdForManaged::<BackingStore>::internal_value_5c5bd }>(
            WasmMemoryObject::managed_backing_store(result.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
            (*this).isolate_,
            BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
        );
        // Register the memory object in the isolate and the isolate in the global
        // registry for the backing store. This must happen before we check if the
        // buffer is stale. If it grows between the registration and the check, we
        // will see it's stale. If it grows after the check, we will receive a
        // broadcast and refresh the buffer on the next access.
        GlobalBackingStoreRegistry::AddSharedWasmMemoryObject(
            (*this).isolate_,
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
            result,
        );
        if JSArrayBuffer::GetByteLength(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            >= BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed)
        {
            // Link the two.
            WasmMemoryObject::SetNewBuffer((*this).isolate_, result, buffer);
        }
        MaybeDirectHandle::<WasmMemoryObject>::new_T_259::<WasmMemoryObject>(result)
    }
}

/// Throws a generic "deserialization failed" exception by default, unless a more
/// specific exception has already been thrown.
pub unsafe fn ThrowDeserializationExceptionIfNonePending(isolate: *mut Isolate) {
    if !Isolate::has_exception(isolate) {
        Isolate::Throw(
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError(Isolate::factory(isolate), message_template::kDataCloneDeserializationError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
}

impl ValueDeserializer {
    pub unsafe fn ReadSharedObject(this: *mut Self) -> MaybeDirectHandle<HeapObject> {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<HeapObject>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let mut shared_object_id: u32 = 0;
        if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut shared_object_id) {
            let isolate = (*this).isolate_;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::<HeapObject>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<HeapObject>::new();
        }
        if (*this).delegate_.is_null() {
            ThrowDeserializationExceptionIfNonePending((*this).isolate_);
            return MaybeDirectHandle::<HeapObject>::new();
        }
        if (*this).shared_object_conveyor_.is_null() {
            let conveyor: *const SharedValueConveyor =
                ((**((*this).delegate_ as *const *const ValueDeserializer_Delegate_vtable)).GetSharedValueConveyor)(
                    (*this).delegate_,
                    (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
                );
            if conveyor.is_null() {
                let isolate_2 = (*this).isolate_;
                if Isolate::has_exception(isolate_2) {
                    return MaybeDirectHandle::<HeapObject>::new_NullMaybeType(kNullMaybe);
                }
                return MaybeDirectHandle::<HeapObject>::new();
            }
            (*this).shared_object_conveyor_ = (*conveyor).private_.get();
        }
        let shared_object = DirectHandle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
            SharedObjectConveyorHandles::GetPersisted((*this).shared_object_conveyor_, shared_object_id),
            (*this).isolate_,
        );
        Self::AddObjectWithID(
            this,
            id,
            internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSReceiver>(
                shared_object,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        MaybeDirectHandle::<HeapObject>::new_T_259::<HeapObject>(shared_object)
    }

    pub unsafe fn ReadHostObject(this: *mut Self) -> MaybeDirectHandle<JSObject> {
        if (*this).delegate_.is_null() {
            return MaybeDirectHandle::<JSObject>::new();
        }
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return MaybeDirectHandle::<JSObject>::new();
        }
        let id = (*this).next_id_;
        (*this).next_id_ = id.wrapping_add(1);
        let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
        let mut object = Local::<crate::include::v8_object::Object>::new();
        if !MaybeLocal::<crate::include::v8_object::Object>::v8_ToLocal_T_const_756_2b9e9(
            &((**((*this).delegate_ as *const *const ValueDeserializer_Delegate_vtable)).ReadHostObject)(
                (*this).delegate_,
                v8_isolate,
            ),
            &raw mut object,
        ) {
            let isolate = (*this).isolate_;
            if Isolate::has_exception(isolate) {
                return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<JSObject>::new();
        }
        let js_object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
            Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&raw const object),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::AddObjectWithID(this, id, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(js_object));
        MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(js_object)
    }
}

/// Copies a vector of property values into an object, given the map that should
/// be used.
pub unsafe fn CommitProperties(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    map: DirectHandle<Map>,
    properties: base_Vector_d161b<DirectHandle<Object>>,
) {
    JSObject::AllocateStorageForMap(isolate, object, map);
    let descriptors = Map::instance_descriptors(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
    );
    let mut range_1 = InternalIndex_Range::new(properties.size());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        // Initializing store.
        JSObject::WriteToField(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            i,
            DescriptorArray::GetDetails(descriptors.op_arrow(), i),
            (*properties.op_index(i.raw_value())).internal_op_deref_const_1a7e3(),
        );
        InternalIndex::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn IsValidObjectKey(value: Tagged_Object, isolate: *mut Isolate) -> bool {
    if IsSmi_Tagged_Object(value) {
        return true;
    }
    let instance_type = Map::instance_type(
        HeapObject::map(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow()).op_arrow(),
    );
    IsName_InstanceType(instance_type) || IsHeapNumber_InstanceType(instance_type)
}

impl ValueDeserializer {
    /// Reads key-value pairs into the object until the specified end tag is
    /// encountered. If successful, returns the number of properties read.
    pub unsafe fn ReadJSObjectProperties(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        end_tag: SerializationTag,
        can_use_transitions: bool,
    ) -> Maybe<u32> {
        let mut num_properties: u32 = 0;
        // Fast path (following map transitions).
        if can_use_transitions {
            let mut transitioning = true;
            let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                (*this).isolate_,
            );
            let mut properties = DirectHandleVector::<Object>::new_T::<Isolate>((*this).isolate_);
            let _properties = rt::guard(&raw mut properties);
            DirectHandleVector::<Object>::reserve(&raw mut properties, 8);
            while transitioning {
                // If there are no more properties, finish.
                let mut tag: SerializationTag = 0;
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag) {
                    return v8_Nothing_135_f3b17();
                }
                if tag == end_tag {
                    Self::ConsumeTag(this, end_tag);
                    CommitProperties(
                        (*this).isolate_,
                        object,
                        map,
                        VectorOf_DirectHandleVector_Object_ref(&raw mut properties)
                            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    );
                    let _cmp = CmpLTImpl_usize_u32(DirectHandleVector::<Object>::size(&raw const properties), u32::MAX);
                    rt::check!(_cmp, V8_Fatal, c"properties.size() < std::numeric_limits<uint32_t>::max()");
                    return v8_Just_T_148_b0ff5::<u32>(DirectHandleVector::<Object>::size(&raw const properties) as u32);
                }
                // Determine the key to be used and the target map to transition to, if
                // possible. Transitioning may abort if the key is not a string, or if no
                // transition was found.
                let mut key = DirectHandle::<Object>::new();
                let mut target = DirectHandle::<Map>::new();
                let mut transition_was_found = false;
                let start_position = (*this).position_;
                let mut byte_length: u32 = 0;
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::ReadTag(this), &raw mut tag)
                    || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut byte_length)
                {
                    return v8_Nothing_135_f3b17();
                }
                let mut expected_transition = pair_42fc::new_fe1a();
                let mut transitions =
                    TransitionsAccessor::new((*this).isolate_, map.internal_op_deref_const_6bcd5(), false);
                if tag == serialization_tag::kOneByteString {
                    let mut key_chars = base_Vector_d161b::<u8>::new();
                    if Maybe::<base_Vector_d161b<u8>>::v8_To_T_const_14235(
                        &Self::ReadRawBytes(this, byte_length as usize),
                        &raw mut key_chars,
                    ) {
                        pair_42fc::op_assign_Handle_String__Handle_Map_0(
                            &raw mut expected_transition,
                            &mut TransitionsAccessor::ExpectedTransition_u8(&raw mut transitions, key_chars),
                        );
                    }
                } else if tag == serialization_tag::kTwoByteString {
                    let mut key_chars = base_Vector_d161b::<u16>::new();
                    if Maybe::<base_Vector_d161b<u16>>::v8_To_T_const_14235(
                        &Self::ReadRawTwoBytes(this, byte_length as usize),
                        &raw mut key_chars,
                    ) {
                        pair_42fc::op_assign_Handle_String__Handle_Map_0(
                            &raw mut expected_transition,
                            &mut TransitionsAccessor::ExpectedTransition_u16(&raw mut transitions, key_chars),
                        );
                    }
                } else if tag == serialization_tag::kUtf8String {
                    let mut key_chars = base_Vector_d161b::<u8>::new();
                    // For ASCII strings, the UTF-8 byte length equals the character
                    // length, so an ASCII string cannot exceed String::kMaxLength.
                    // Non-ASCII or overly long strings fall back to ReadObject() below.
                    if byte_length <= String_::kMaxLength
                        && Maybe::<base_Vector_d161b<u8>>::v8_To_T_const_14235(
                            &Self::ReadRawBytes(this, byte_length as usize),
                            &raw mut key_chars,
                        )
                        && String_::IsAscii_u8_ptr(key_chars.begin(), byte_length)
                    {
                        pair_42fc::op_assign_Handle_String__Handle_Map_0(
                            &raw mut expected_transition,
                            &mut TransitionsAccessor::ExpectedTransition_u8(&raw mut transitions, key_chars),
                        );
                    }
                }
                if !expected_transition.first.is_null() {
                    transition_was_found = true;
                    key = DirectHandle::<Object>::new_T_669::<String_>(expected_transition.first);
                    target = expected_transition.second;
                }
                if !transition_was_found {
                    (*this).position_ = start_position;
                    if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut key)
                        || !IsValidObjectKey(key.internal_op_deref_const_1a7e3(), (*this).isolate_)
                    {
                        return v8_Nothing_135_f3b17();
                    }
                    if IsString(key.internal_op_deref_const_1a7e3()) {
                        key = DirectHandle::<Object>::new_T_669::<String_>(
                            Factory::InternalizeString_String__DirectHandle_String_(
                                Isolate::factory((*this).isolate_),
                                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                                    key,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            ),
                        );
                        // Don't reuse |transitions| because it could be stale.
                        transitioning = TransitionsAccessor::FindTransitionToField(
                            &mut TransitionsAccessor::new((*this).isolate_, map.internal_op_deref_const_6bcd5(), false),
                            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                                key,
                                SourceLocation::CurrentIfDebug(),
                            ),
                        )
                        .internal_ToHandle_T_const_35_257d1(&raw mut target);
                    } else {
                        transitioning = false;
                    }
                }
                // Read the value that corresponds to it.
                let mut value = DirectHandle::<Object>::new();
                if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut value) {
                    return v8_Nothing_135_f3b17();
                }
                // If still transitioning and the value fits the field representation
                // (though generalization may be required), store the property value so
                // that we can copy them all at once. Otherwise, stop transitioning.
                if transitioning {
                    // Deserializaton of |value| might have deprecated current |target|,
                    // ensure we are working with the up-to-date version.
                    target = Map::Update((*this).isolate_, target);
                    if !Map::is_dictionary_map(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                        let descriptor = InternalIndex::new(DirectHandleVector::<Object>::size(&raw const properties));
                        let details = DescriptorArray::GetDetails(
                            Map::instance_descriptors(target.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                .op_arrow(),
                            descriptor,
                        );
                        let expected_representation = details.representation();
                        if Object::FitsRepresentation(
                            value.internal_op_deref_const_1a7e3(),
                            expected_representation,
                            true,
                        ) {
                            if expected_representation.IsHeapObject()
                                && !FieldType::NowContains_DirectHandle_Object(
                                    DescriptorArray::GetFieldType(
                                        Map::instance_descriptors(
                                            target.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        )
                                        .op_arrow(),
                                        descriptor,
                                    ),
                                    value,
                                )
                            {
                                let value_type = Object::OptimalType(
                                    value.internal_op_deref_const_1a7e3(),
                                    (*this).isolate_,
                                    expected_representation,
                                );
                                MapUpdater::GeneralizeField_Isolate_ptr(
                                    (*this).isolate_,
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
                let _cmp = CmpLTImpl_usize_u32(DirectHandleVector::<Object>::size(&raw const properties), u32::MAX);
                rt::check!(_cmp, V8_Fatal, c"properties.size() < std::numeric_limits<uint32_t>::max()");
                rt::check!(
                    !Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map->is_dictionary_map()"
                );
                CommitProperties(
                    (*this).isolate_,
                    object,
                    map,
                    VectorOf_DirectHandleVector_Object_ref(&raw mut properties)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                );
                num_properties = DirectHandleVector::<Object>::size(&raw const properties) as u32;
                // We checked earlier that IsValidObjectKey(key).
                rt::local!(lookup_key, PropertyKey);
                PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, (*this).isolate_, key);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    (*this).isolate_,
                    DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                    *lookup_key,
                    LookupIterator::OWN,
                );
                if LookupIterator::state(it) != LookupIterator::NOT_FOUND
                    || JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                        it,
                        value,
                        NONE,
                        JSObject::DONT_FORCE_FIELD,
                        enforce_define_semantics::kSet,
                    )
                    .is_null()
                {
                    return v8_Nothing_135_f3b17();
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
                if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag) {
                    return v8_Nothing_135_f3b17();
                }
                if tag == end_tag {
                    Self::ConsumeTag(this, end_tag);
                    return v8_Just_T_140_d378b::<u32>(num_properties);
                }
                let mut key = DirectHandle::<Object>::new();
                if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut key)
                    || !IsValidObjectKey(key.internal_op_deref_const_1a7e3(), (*this).isolate_)
                {
                    return v8_Nothing_135_f3b17();
                }
                let mut value = DirectHandle::<Object>::new();
                if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut value) {
                    return v8_Nothing_135_f3b17();
                }
                // We checked earlier that IsValidObjectKey(key).
                rt::local!(lookup_key, PropertyKey);
                PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, (*this).isolate_, key);
                rt::local!(it, LookupIterator);
                LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                    it,
                    (*this).isolate_,
                    DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                    *lookup_key,
                    LookupIterator::OWN,
                );
                if LookupIterator::state(it) != LookupIterator::NOT_FOUND
                    || JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                        it,
                        value,
                        NONE,
                        JSObject::DONT_FORCE_FIELD,
                        enforce_define_semantics::kSet,
                    )
                    .is_null()
                {
                    return v8_Nothing_135_f3b17();
                }
            }
            num_properties = num_properties.wrapping_add(1);
        }
    }

    /// Manipulating the map from IDs to reified objects.
    pub unsafe fn HasObjectWithID(this: *mut Self, id: u32) -> bool {
        id < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            (*this).id_map_.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )) && !IsTheHole(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            (*this).id_map_.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            id,
        ))
    }

    pub unsafe fn GetObjectWithID(this: *mut Self, id: u32) -> MaybeDirectHandle<JSReceiver> {
        if id
            >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                (*this).id_map_.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ))
        {
            return MaybeDirectHandle::<JSReceiver>::new();
        }
        let value = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            (*this).id_map_.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            id,
        );
        if IsTheHole(value) {
            return MaybeDirectHandle::<JSReceiver>::new();
        }
        MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(
            DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            ),
        )
    }

    pub unsafe fn AddObjectWithID(this: *mut Self, id: u32, object: DirectHandle<JSReceiver>) {
        let new_array =
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FixedArray::SetAndGrow_Handle_DirectHandle_Object(
                (*this).isolate_,
                (*this).id_map_,
                id,
                DirectHandle::<Object>::new_T_669::<JSReceiver>(object),
            ));
        // If the dictionary was reallocated, update the global handle.
        if !new_array.is_identical_to::<FixedArray>((*this).id_map_) {
            GlobalHandles::Destroy((*this).id_map_.base.location());
            (*this).id_map_ = GlobalHandles::internal_Create_T_19_50ebd::<FixedArray>(
                Isolate::global_handles((*this).isolate_),
                new_array.internal_op_deref_const_6bcd5(),
            );
        }
    }
}

pub unsafe fn SetPropertiesFromKeyValuePairs(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    data: *mut DirectHandle<Object>,
    num_properties: u32,
) -> Maybe<bool> {
    let mut i: u32 = 0;
    while i < 2u32.wrapping_mul(num_properties) {
        {
            let key = *data.offset(i as isize);
            if !IsValidObjectKey(key.internal_op_deref_const_1a7e3(), isolate) {
                return v8_Nothing_135_9b137();
            }
            let value = *data.offset(i.wrapping_add(1) as isize);
            rt::local!(lookup_key, PropertyKey);
            PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(object),
                *lookup_key,
                LookupIterator::OWN,
            );
            if LookupIterator::state(it) != LookupIterator::NOT_FOUND
                || JSObject::DefineOwnPropertyIgnoreAttributes_Object_DirectHandle(
                    it,
                    value,
                    NONE,
                    JSObject::DONT_FORCE_FIELD,
                    enforce_define_semantics::kSet,
                )
                .is_null()
            {
                return v8_Nothing_135_9b137();
            }
        }
        i = i.wrapping_add(2);
    }
    v8_Just_T_148_b0ff5::<bool>(true)
}

impl ValueDeserializer {
    /// Reads an object, consuming the entire buffer.
    ///
    /// This is required for the legacy "version 0" format, which did not allow
    /// reference deduplication, and instead relied on a "stack" model for
    /// deserializing, with the contents of objects and arrays provided first.
    pub unsafe fn ReadObjectUsingEntireBufferForLegacyFormat(this: *mut Self) -> MaybeDirectHandle<Object> {
        let mut scope = HandleScope::new((*this).isolate_);
        let _scope = rt::guard(&raw mut scope);
        let mut stack = DirectHandleVector::<Object>::new_T::<Isolate>((*this).isolate_);
        let _stack = rt::guard(&raw mut stack);
        while (*this).position_ < (*this).end_ {
            let mut tag: SerializationTag = 0;
            if !Maybe::<u8>::v8_To_T_const_78c1d(&Self::PeekTag(this), &raw mut tag) {
                break;
            }
            let mut new_object = DirectHandle::<Object>::new();
            match tag {
                serialization_tag::kEndJSObject => {
                    Self::ConsumeTag(this, serialization_tag::kEndJSObject);
                    // JS Object: Read the last 2*n values from the stack and use them as
                    // key-value pairs.
                    let mut num_properties: u32 = 0;
                    if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut num_properties)
                        || DirectHandleVector::<Object>::size(&raw const stack) / 2 < num_properties as usize
                    {
                        Isolate::Throw(
                            (*this).isolate_,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewError(
                                    Isolate::factory((*this).isolate_),
                                    message_template::kDataCloneDeserializationError,
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return MaybeDirectHandle::<Object>::new();
                    }
                    let begin_properties = DirectHandleVector::<Object>::size(&raw const stack)
                        .wrapping_sub(2usize.wrapping_mul(num_properties as usize));
                    let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                        Isolate::factory((*this).isolate_),
                        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(
                            (*this).isolate_,
                        )),
                        allocation_type::kYoung,
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    ));
                    if num_properties != 0
                        && !SetPropertiesFromKeyValuePairs(
                            (*this).isolate_,
                            js_object,
                            DirectHandleVector::<Object>::op_index(&raw mut stack, begin_properties),
                            num_properties,
                        )
                        .FromMaybe(&false)
                    {
                        ThrowDeserializationExceptionIfNonePending((*this).isolate_);
                        return MaybeDirectHandle::<Object>::new();
                    }
                    DirectHandleVector::<Object>::resize(&raw mut stack, begin_properties);
                    new_object = DirectHandle::<Object>::new_T_669::<JSObject>(js_object);
                }
                serialization_tag::kEndSparseJSArray => {
                    Self::ConsumeTag(this, serialization_tag::kEndSparseJSArray);
                    // Sparse JS Array: Read the last 2*|num_properties| from the stack.
                    let mut num_properties: u32 = 0;
                    let mut length: u32 = 0;
                    if !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut num_properties)
                        || !Maybe::<u32>::v8_To_T_const_78c1d(&Self::ReadVarint_u32(this), &raw mut length)
                        || DirectHandleVector::<Object>::size(&raw const stack) / 2 < num_properties as usize
                    {
                        Isolate::Throw(
                            (*this).isolate_,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Factory::NewError(
                                    Isolate::factory((*this).isolate_),
                                    message_template::kDataCloneDeserializationError,
                                )
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ),
                            std::ptr::null_mut::<MessageLocation>(),
                            false,
                        );
                        return MaybeDirectHandle::<Object>::new();
                    }
                    let js_array = DirectHandle::<JSArray>::internal_new_T_674_f08ef(Factory::NewJSArray(
                        Isolate::factory((*this).isolate_),
                        0,
                        TERMINAL_FAST_ELEMENTS_KIND,
                        allocation_type::kYoung,
                    ));
                    if JSArray::SetLength((*this).isolate_, js_array, length).v8_IsEmpty_const_ccf13() {
                        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                    }
                    let begin_properties = DirectHandleVector::<Object>::size(&raw const stack)
                        .wrapping_sub(2usize.wrapping_mul(num_properties as usize));
                    if num_properties != 0
                        && !SetPropertiesFromKeyValuePairs(
                            (*this).isolate_,
                            DirectHandle::<JSObject>::new_T_669::<JSArray>(js_array),
                            DirectHandleVector::<Object>::op_index(&raw mut stack, begin_properties),
                            num_properties,
                        )
                        .FromMaybe(&false)
                    {
                        ThrowDeserializationExceptionIfNonePending((*this).isolate_);
                        return MaybeDirectHandle::<Object>::new();
                    }
                    DirectHandleVector::<Object>::resize(&raw mut stack, begin_properties);
                    new_object = DirectHandle::<Object>::new_T_669::<JSArray>(js_array);
                }
                serialization_tag::kEndDenseJSArray => {
                    // This was already broken in Chromium, and apparently wasn't missed.
                    Isolate::Throw(
                        (*this).isolate_,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewError(
                                Isolate::factory((*this).isolate_),
                                message_template::kDataCloneDeserializationError,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::<Object>::new();
                }
                _ => {
                    if !Self::ReadObject(this).internal_ToHandle_T_const_282_87837(&raw mut new_object) {
                        return MaybeDirectHandle::<Object>::new();
                    }
                }
            }
            DirectHandleVector::<Object>::push_back(&raw mut stack, new_object);
        }
        (*this).position_ = (*this).end_;
        if DirectHandleVector::<Object>::size(&raw const stack) != 1 {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError(
                        Isolate::factory((*this).isolate_),
                        message_template::kDataCloneDeserializationError,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(HandleScope::CloseAndEscape_Object_DirectHandle(
            &raw mut scope,
            *DirectHandleVector::<Object>::op_index(&raw mut stack, 0),
        ))
    }
}

/// *
/// Writes V8 objects in a binary format that allows the objects to be cloned
/// according to the HTML structured clone algorithm.
///
/// Format is based on Blink's previous serialization logic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer {
    pub isolate_: *mut Isolate,
    pub delegate_: *mut ValueSerializer_Delegate,
    pub buffer_: *mut u8,
    pub buffer_size_: usize,
    pub buffer_capacity_: usize,
    pub has_custom_host_objects_: bool,
    pub treat_array_buffer_views_as_host_objects_: bool,
    pub out_of_memory_: bool,
    pub zone_: Zone,
    /// To avoid extra lookups in the identity map, ID+1 is actually stored in the
    /// map (checking if the used identity is zero is the fast way of checking if
    /// the entry is new).
    pub id_map_: internal_IdentityMap_77165<u32>,
    pub next_id_: u32,
    /// A similar map, for transferred array buffers.
    pub array_buffer_transfer_map_: internal_IdentityMap_77165<u32>,
    /// The conveyor used to keep shared objects alive.
    pub shared_object_conveyor_: *mut SharedObjectConveyorHandles,
    pub share_immutable_array_buffer_: ValueSerializer_SharedImmutableArrayBufferMode,
    pub shared_immutable_backing_stores_: __Cr_vector_shared_ptr_BackingStore_ac584,
}

impl ValueSerializer {
    #[inline]
    pub unsafe fn ReleaseSharedImmutableBackingStores(
        ret: *mut __Cr_vector_shared_ptr_BackingStore_ac584,
        this: *mut Self,
    ) {
        *ret = __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_new_T_8c437(
            &raw mut (*this).shared_immutable_backing_stores_,
        );
    }
}

/// Deserializes values from data written with ValueSerializer, or a compatible
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer {
    pub isolate_: *mut Isolate,
    pub delegate_: *mut ValueDeserializer_Delegate,
    pub position_: *const u8,
    pub end_: *const u8,
    pub version_: u32,
    pub next_id_: u32,
    pub version_13_broken_data_mode_: bool,
    pub suppress_deserialization_errors_: bool,
    /// Always global handles.
    pub id_map_: Handle<FixedArray>,
    pub array_buffer_transfer_map_: MaybeHandle<SimpleNumberDictionary>,
    /// The conveyor used to keep shared objects alive.
    pub shared_object_conveyor_: *const SharedObjectConveyorHandles,
    pub shared_immutable_backing_stores_: __Cr_vector_shared_ptr_BackingStore_ac584,
}

impl ValueDeserializer {
    /// Reads the underlying wire format version. Likely mostly to be useful to
    /// legacy code reading old wire format versions. Must be called after
    /// ReadHeader.
    #[inline]
    pub unsafe fn GetWireFormatVersion(this: *const Self) -> u32 { (*this).version_ }

    #[inline]
    pub unsafe fn SetSharedImmutableBackingStores(
        this: *mut Self,
        stores: *mut __Cr_vector_shared_ptr_BackingStore_ac584,
    ) {
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_op_assign_T_e0f4b(
            &raw mut (*this).shared_immutable_backing_stores_,
            stores,
        );
    }
}
