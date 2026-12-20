// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/access-builder.cc, src/compiler/access-builder.h

use crate::include::v8_internal::{
    EXTERNAL_POINTER_NULL_TAG, EXTERNAL_STRING_RESOURCE_DATA_TAG, FAST_API_EXTERNAL_TYPE_TAG,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{
    EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY,
    EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY,
    EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType, TAGGED_SIZE,
};
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{MapRef, OptionalRef};
use crate::src::compiler::js_operator::ForInMode;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    BaseNameDictionary, NEXT_ENUMERATION_INDEX_INDEX, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{ElementsKind, is_double_elements_kind, is_fast_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::hash_table::HashTableBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_collection::{JSCollection, JSWeakCollection};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::js_objects::{
    JSDate, JSDateFieldIndex, JSExternalObject, JSIteratorResult, JSObject, JSPrimitiveWrapper, JSStringIterator,
};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashTable};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{Representation, RepresentationKind};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ConsString, ExternalString, SeqOneByteString, SeqTwoByteString, SlicedString, String, ThinString,
};
use crate::src::objects::union::UnionHeapObject;
use crate::src::sandbox::trusted_pointer_tag::{REGEXP_DATA_TRUSTED_POINTER_TAG, TRUSTED_POINTER_NULL_TAG};
use crate::src::wasm::wasm_objects::{WasmArray, WasmDispatchTable};
use rt::offset_of;

/// This access builder provides a set of static methods constructing commonly
/// used FieldAccess and ElementAccess descriptors. These descriptors serve as
/// parameters to simplified load/store operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessBuilder {
    pub _empty: u8,
}

impl AccessBuilder {
    /// Provides access to JSTypedArray::byteLength() field.
    #[inline]
    pub unsafe fn for_js_typed_array_byte_length() -> FieldAccess { Self::for_js_array_buffer_view_byte_length() }

    #[inline]
    pub unsafe fn for_js_data_view_byte_length() -> FieldAccess { Self::for_js_array_buffer_view_byte_length() }

    // ===========================================================================
    // Access to external values (based on external references).

    /// Provides access to an int_ptr field identified by an external reference.
    pub unsafe fn for_external_int_ptr() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::UntaggedBase,
                0,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::IntPtr(),
                WriteBarrierKind::NoWriteBarrier,
                c"ExternalIntPtr".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    // ===========================================================================
    // Access to heap object fields and elements (based on tagged pointer).

    /// Provides access to HeapObject::map() field.
    pub unsafe fn for_map(
        write_barrier: WriteBarrierKind,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(HeapObject, map) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::MapInHeader(),
                write_barrier,
                c"Map".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).shared_base = shared_base;
        *access
    }

    /// Provides access to HeapNumber::value() field.
    pub unsafe fn for_heap_number_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(HeapNumber, value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).float64,
                MachineType::Float64(),
                WriteBarrierKind::NoWriteBarrier,
                c"HeapNumberValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to ContextCell fields.
    pub unsafe fn for_context_cell_state() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ContextCell, state) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"ForContextCellState".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_context_cell_tagged_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ContextCell, tagged_value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"ForContextCellTaggedValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_context_cell_int32_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ContextCell, double_value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"ForContextCellInt32Value".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_context_cell_float64_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ContextCell, double_value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).float64,
                MachineType::Float64(),
                WriteBarrierKind::NoWriteBarrier,
                c"ContextCellFloat64Value".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to HeapNumber::value() and Oddball::to_number_raw() fields.
    /// This is the same as for_heap_number_value, except it documents (and static
    /// asserts) that both inputs are valid.
    pub unsafe fn for_heap_number_or_oddball_value() -> FieldAccess {
        const { assert!(offset_of!(HeapNumber, value) as i32 as usize == offset_of!(Oddball, to_number_raw)) };
        Self::for_heap_number_value()
    }

    /// Provides access to BigInt's bit field.
    pub unsafe fn for_bigint_bitfield() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(BigInt, base.bitfield) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"BigIntBitfield".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to BigInt's least significant digit on 64 bit
    /// architectures. Do not use this on 32 bit architectures.
    pub unsafe fn for_bigint_least_significant_digit64() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                BigIntBase::offset_of_data_start(),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).big_uint64,
                MachineType::Uint64(),
                WriteBarrierKind::NoWriteBarrier,
                c"BigIntLeastSignificantDigit64".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSObject::properties() field.
    pub unsafe fn for_js_object_properties_or_hash() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSObject, base.properties_or_hash) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSObjectPropertiesOrHash".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSObject::properties() field for known pointers.
    pub unsafe fn for_js_object_properties_or_hash_known_pointer() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSObject, base.properties_or_hash) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSObjectPropertiesOrHashKnownPointer".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSObject::elements() field.
    pub unsafe fn for_js_object_elements() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSObject, elements) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSObjectElements".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSObject inobject property fields.
    pub unsafe fn for_js_object_in_object_property(map: MapRef, index: i32, machine_type: MachineType) -> FieldAccess {
        let offset = MapRef::get_in_object_property_offset(&raw const map, index);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                machine_type,
                WriteBarrierKind::FullWriteBarrier,
                c"JSObjectInObjectProperty".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_js_object_offset(offset: i32, write_barrier_kind: WriteBarrierKind) -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                write_barrier_kind,
                c"JSObjectOffset".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSCollecton::table() field.
    pub unsafe fn for_js_collection_table() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSCollection, table) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSCollectionTable".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSWeakCollection::table() field
    /// (an EphemeronHashTable for JSWeakMap/JSWeakSet).
    pub unsafe fn for_js_weak_collection_table() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSWeakCollection, table) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSWeakCollectionTable".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSCollectionIterator::table() field.
    pub unsafe fn for_js_collection_iterator_table() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSCollectionIterator, table) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSCollectionIteratorTable".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSCollectionIterator::index() field.
    pub unsafe fn for_js_collection_iterator_index() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSCollectionIterator, index) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).fixed_array_length_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSCollectionIteratorIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to an external_pointer through the JSExternalObject::value()
    /// field.
    pub unsafe fn for_js_external_object_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSExternalObject, value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::external_pointer(),
                MachineType::Pointer(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSExternalObjectValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                FAST_API_EXTERNAL_TYPE_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSExternalObject::value() field.
    pub unsafe fn for_js_external_object_pointer_handle() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSExternalObject, value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint32,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSExternalObjectPointerHandle".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSFunction::prototype_or_initial_map() field.
    pub unsafe fn for_js_function_prototype_or_initial_map() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSFunctionWithPrototype, prototype_or_initial_map) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSFunctionPrototypeOrInitialMap".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSFunction::context() field.
    pub unsafe fn for_js_function_context() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSFunction, context) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSFunctionContext".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSFunction::shared() field.
    pub unsafe fn for_js_function_shared_function_info() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSFunction, shared_function_info) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSFunctionSharedFunctionInfo".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSFunction::feedback_cell() field.
    pub unsafe fn for_js_function_feedback_cell() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSFunction, feedback_cell) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSFunctionFeedbackCell".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        // The feedback cell is only set when the JSFunction is allocated, so treat
        // it as const.
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSFunction::dispatch_handle() field.
    pub unsafe fn for_js_function_dispatch_handle_no_write_barrier() -> FieldAccess {
        // We currently don't require write barriers when writing dispatch handles of
        // JSFunctions because they are loaded from the function's FeedbackCell and
        // so must already be reachable. If this ever changes, we'll need to
        // implement write barrier support for dispatch handles in generated code.
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSFunction, dispatch_handle) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSFunctionDispatchHandle".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSBoundFunction::bound_target_function() field.
    pub unsafe fn for_js_bound_function_bound_target_function() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSBoundFunction, bound_target_function) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::callable(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSBoundFunctionBoundTargetFunction".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSBoundFunction::bound_this() field.
    pub unsafe fn for_js_bound_function_bound_this() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSBoundFunction, bound_this) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSBoundFunctionBoundThis".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSBoundFunction::bound_arguments() field.
    pub unsafe fn for_js_bound_function_bound_arguments() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSBoundFunction, bound_arguments) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSBoundFunctionBoundArguments".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::context() field.
    pub unsafe fn for_js_generator_object_context() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, context) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSGeneratorObjectContext".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::function() field.
    pub unsafe fn for_js_generator_object_function() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, function) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::callable_function(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSGeneratorObjectFunction".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::receiver() field.
    pub unsafe fn for_js_generator_object_receiver() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, receiver) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSGeneratorObjectReceiver".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::continuation() field.
    pub unsafe fn for_js_generator_object_continuation() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, continuation) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSGeneratorObjectContinuation".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::input_or_debug_pos() field.
    pub unsafe fn for_js_generator_object_input_or_debug_pos() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSGeneratorObjectInputOrDebugPos".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::parameters_and_registers() field.
    pub unsafe fn for_js_generator_object_parameters_and_registers() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSGeneratorObjectParametersAndRegisters".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSGeneratorObject::resume_mode() field.
    pub unsafe fn for_js_generator_object_resume_mode() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSGeneratorObject, resume_mode) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSGeneratorObjectResumeMode".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSAsyncFunctionObject::promise() field.
    pub unsafe fn for_js_async_function_object_promise() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSAsyncFunctionObject, promise) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::other_object(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSAsyncFunctionObjectPromise".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSAsyncFunctionObject::await_resolve_closure() field.
    pub unsafe fn for_js_async_function_object_await_resolve_closure() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSAsyncFunctionObjectAwaitResolveClosure".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSAsyncFunctionObject::await_reject_closure() field.
    pub unsafe fn for_js_async_function_object_await_reject_closure() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSAsyncFunctionObjectAwaitRejectClosure".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSAsyncGeneratorObject::queue() field.
    pub unsafe fn for_js_async_generator_object_queue() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSAsyncGeneratorObject, queue) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSAsyncGeneratorObjectQueue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSAsyncGeneratorObject::is_awaiting() field.
    pub unsafe fn for_js_async_generator_object_is_awaiting() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSAsyncGeneratorObjectIsAwaiting".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSArray::length() field.
    pub unsafe fn for_js_array_length_with_elements_kind(elements_kind: ElementsKind) -> FieldAccess {
        let type_cache = TypeCache::get();
        let mut access = Self::for_js_array_length();
        if is_double_elements_kind(elements_kind) {
            access.type_ = (*type_cache).fixed_double_array_length_type;
            access.machine_type = MachineType::TaggedSigned();
            access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
        } else if is_fast_elements_kind(elements_kind) {
            access.type_ = (*type_cache).fixed_array_length_type;
            access.machine_type = MachineType::TaggedSigned();
            access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
        }
        access
    }

    pub unsafe fn for_js_array_length() -> FieldAccess {
        let type_cache = TypeCache::get();
        {
            rt::local!(
                v = FieldAccess::construct(
                    BaseTaggedness::TaggedBase,
                    offset_of!(JSArray, length) as i32,
                    MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                    OptionalRef::<MapRef>::new(),
                    (*type_cache).js_array_length_type,
                    MachineType::AnyTagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    c"JSArrayLength".as_ptr(),
                    ConstFieldInfo::none(),
                    false,
                    EXTERNAL_POINTER_NULL_TAG,
                    TRUSTED_POINTER_NULL_TAG,
                    false,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false)
                )
            );
            *v
        }
    }

    /// Provides access to JSArrayBuffer::bit_field() field.
    pub unsafe fn for_js_array_buffer_bit_field() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayBuffer, bit_field) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint8,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSArrayBufferBitField".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSArrayBuffer::byteLength() field.
    pub unsafe fn for_js_array_buffer_byte_length() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayBuffer, raw_byte_length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).js_array_buffer_byte_length_type,
                MachineType::UintPtr(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSArrayBufferByteLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_bounded_size_access = true;
        *access
    }

    /// Provides access to JSArrayBufferView::buffer() field.
    pub unsafe fn for_js_array_buffer_view_buffer() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayBufferView, buffer) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSArrayBufferViewBuffer".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSArrayBufferView::byteLength() field.
    pub unsafe fn for_js_array_buffer_view_byte_length() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayBufferView, raw_byte_length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).js_array_buffer_view_byte_length_type,
                MachineType::UintPtr(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSArrayBufferViewByteLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_bounded_size_access = true;
        *access
    }

    /// Provides access to JSArrayBufferView::byteOffset() field.
    pub unsafe fn for_js_array_buffer_view_byte_offset() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayBufferView, raw_byte_offset) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).js_array_buffer_view_byte_offset_type,
                MachineType::UintPtr(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSArrayBufferViewByteOffset".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_bounded_size_access = true;
        *access
    }

    /// Provides access to JSArrayBufferView::bitfield() field
    pub unsafe fn for_js_array_buffer_view_bit_field() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayBufferView, bit_field) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint32,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSArrayBufferViewBitField".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSTypedArray::base_pointer() field.
    pub unsafe fn for_js_typed_array_base_pointer() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSTypedArray, base_pointer) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSTypedArrayBasePointer".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSTypedArray::external_pointer() field.
    pub unsafe fn for_js_typed_array_external_pointer() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSTypedArray, external_pointer) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::sandboxed_pointer(),
                MachineType::SandboxedPointer(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSTypedArrayExternalPointer".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSDataView::data_pointer() field.
    pub unsafe fn for_js_data_view_data_pointer() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSDataViewOrRabGsabDataView, data_pointer) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::sandboxed_pointer(),
                MachineType::SandboxedPointer(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSDataViewDataPointer".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSDate::value() field.
    pub unsafe fn for_js_date_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSDate, value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).js_date_value_type,
                MachineType::Float64(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSDateValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSDate fields.
    pub unsafe fn for_js_date_field(index: JSDateFieldIndex) -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                (offset_of!(JSDate, year) as i32).wrapping_add((index as i32).wrapping_mul(TAGGED_SIZE)),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                *(&raw const (*TypeCache::get()).js_date_fields as *const Type).offset(index as isize),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSDateField".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSIteratorResult::done() field.
    pub unsafe fn for_js_iterator_result_done() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                JSIteratorResult::DONE_OFFSET as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSIteratorResultDone".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSIteratorResult::value() field.
    pub unsafe fn for_js_iterator_result_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                JSIteratorResult::VALUE_OFFSET as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSIteratorResultValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_js_primitive_wrapper_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSPrimitiveWrapper, value) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSPrimitiveWrapperValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSRegExp::data() field.
    pub unsafe fn for_js_regexp_data() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSRegExp, data) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TrustedPointer(),
                WriteBarrierKind::TrustedPointerWriteBarrier,
                c"JSRegExpData".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                REGEXP_DATA_TRUSTED_POINTER_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSRegExp::flags() field.
    pub unsafe fn for_js_regexp_flags() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSRegExp, flags) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSRegExpFlags".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSRegExp::last_index() field.
    pub unsafe fn for_js_regexp_last_index() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                JSRegExp::LAST_INDEX_OFFSET,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSRegExpLastIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to FixedArray::length() field.
    /// TODO(dmercadier): get rid of for_fixed_array_length_legacy once we get rid of
    /// Turbofan. It's currently only used to make Turbofan's escape analysis
    /// happy.
    pub unsafe fn for_fixed_array_length_legacy() -> FieldAccess {
        // TF escape analysis expects all slots to be aligned to TAGGED_SIZE,
        // therefore we store length+padding as a single 64-bit value when pointer
        // compression is disabled on 64-bit little-endian architectures.
        // On big-endian, we use Uint32 to access the uint32_t
        // length field directly.
        // TAGGED_SIZE_8_BYTES && !V8_TARGET_BIG_ENDIAN
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FixedArray, base.base.length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).fixed_array_length_type,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"FixedArrayLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    pub unsafe fn for_fixed_array_length() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FixedArray, base.base.length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).fixed_array_length_type,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"FixedArrayLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to Context::length() field.
    pub unsafe fn for_context_length() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Context, length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).context_length_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"ContextLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to WeakFixedArray::length() field.
    pub unsafe fn for_weak_fixed_array_length() -> FieldAccess {
        // TF escape analysis expects all slots to be aligned to TAGGED_SIZE,
        // therefore we store length+padding as a single 64-bit value when pointer
        // compression is disabled on 64-bit little-endian architectures.
        // On big-endian, we use Uint32 to access the uint32_t
        // length field directly.
        // TAGGED_SIZE_8_BYTES && !V8_TARGET_BIG_ENDIAN
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(WeakFixedArray, base.base.length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).weak_fixed_array_length_type,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"WeakFixedArrayLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to SloppyArgumentsElements::context() field.
    pub unsafe fn for_sloppy_arguments_elements_context() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(SloppyArgumentsElements, context) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"SloppyArgumentsElementsContext".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to SloppyArgumentsElements::arguments() field.
    pub unsafe fn for_sloppy_arguments_elements_arguments() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(SloppyArgumentsElements, arguments) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"SloppyArgumentsElementsArguments".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to PropertyArray::length() field.
    pub unsafe fn for_property_array_length_and_hash() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(PropertyArray, length_and_hash) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"PropertyArrayLengthAndHash".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to DescriptorArray::enum_cache() field.
    pub unsafe fn for_descriptor_array_enum_cache() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(DescriptorArray, enum_cache) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"DescriptorArrayEnumCache".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Map::bit_field() byte.
    pub unsafe fn for_map_bit_field() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, bit_field) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint8,
                MachineType::Uint8(),
                WriteBarrierKind::NoWriteBarrier,
                c"MapBitField".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Map::bit_field2() byte.
    pub unsafe fn for_map_bit_field2() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, bit_field2) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint8,
                MachineType::Uint8(),
                WriteBarrierKind::NoWriteBarrier,
                c"MapBitField2".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Map::bit_field3() field.
    pub unsafe fn for_map_bit_field3() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, bit_field3) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"MapBitField3".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Map::descriptors() field.
    pub unsafe fn for_map_descriptors() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, instance_descriptors) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"MapDescriptors".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Map::instance_type() field.
    pub unsafe fn for_map_instance_type() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, instance_type) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint16,
                MachineType::Uint16(),
                WriteBarrierKind::NoWriteBarrier,
                c"MapInstanceType".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to Map::prototype() field.
    pub unsafe fn for_map_prototype() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, prototype) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"MapPrototype".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Map::native_context() field.
    pub unsafe fn for_map_native_context() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"MapNativeContext".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Module::regular_exports() field.
    pub unsafe fn for_module_regular_exports() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(SourceTextModule, regular_exports) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"ModuleRegularExports".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Module::regular_imports() field.
    pub unsafe fn for_module_regular_imports() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(SourceTextModule, regular_imports) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"ModuleRegularImports".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Name::raw_hash_field() field.
    pub unsafe fn for_name_raw_hash_field() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Name, raw_hash_field) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::unsigned32(),
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"NameRawHashField".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to String::length() field.
    pub unsafe fn for_string_length() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(String, length) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).string_length_type,
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"StringLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to ConsString::first() field.
    pub unsafe fn for_cons_string_first() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ConsString, first) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::string(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"ConsStringFirst".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        // Not immutable since flattening can mutate.
        (*access).is_immutable = false;
        *access
    }

    /// Provides access to ConsString::second() field.
    pub unsafe fn for_cons_string_second() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ConsString, second) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::string(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"ConsStringSecond".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        // Not immutable since flattening can mutate.
        (*access).is_immutable = false;
        *access
    }

    /// Provides access to ThinString::actual() field.
    pub unsafe fn for_thin_string_actual() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ThinString, actual) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::string(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"ThinStringActual".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to SlicedString::offset() field.
    pub unsafe fn for_sliced_string_offset() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(SlicedString, offset) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"SlicedStringOffset".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to SlicedString::parent() field.
    pub unsafe fn for_sliced_string_parent() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(SlicedString, parent) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::string(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"SlicedStringParent".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to ExternalString::resource_data() field.
    pub unsafe fn for_external_string_resource_data() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ExternalString, resource_data) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::external_pointer(),
                MachineType::Pointer(),
                WriteBarrierKind::NoWriteBarrier,
                c"ExternalStringResourceData".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_STRING_RESOURCE_DATA_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to SeqOneByteString characters.
    pub unsafe fn for_seq_one_byte_string_character() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            SeqOneByteString::offset_of_data_start(),
            (*TypeCache::get()).uint8,
            MachineType::Uint8(),
            WriteBarrierKind::NoWriteBarrier,
        );
        access
    }

    /// Provides access to SeqTwoByteString characters.
    pub unsafe fn for_seq_two_byte_string_character() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            SeqTwoByteString::offset_of_data_start(),
            (*TypeCache::get()).uint16,
            MachineType::Uint16(),
            WriteBarrierKind::NoWriteBarrier,
        );
        access
    }

    /// Provides access to JSArrayIterator::iterated_object() field.
    pub unsafe fn for_js_array_iterator_iterated_object() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayIterator, iterated_object) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::receiver(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSArrayIteratorIteratedObject".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSArrayIterator::next_index() field.
    pub unsafe fn for_js_array_iterator_next_index() -> FieldAccess {
        // In generic case, cap to 2^53-1 (per to_length() in spec) via
        // kPositiveSafeInteger
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayIterator, next_index) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).positive_safe_integer,
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"JSArrayIteratorNextIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSArrayIterator::kind() field.
    pub unsafe fn for_js_array_iterator_kind() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSArrayIterator, kind) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).js_array_iterator_kind_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSArrayIteratorKind".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSStringIterator::string() field.
    pub unsafe fn for_js_string_iterator_string() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSStringIterator, string) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::string(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"JSStringIteratorString".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to JSStringIterator::index() field.
    pub unsafe fn for_js_string_iterator_index() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(JSStringIterator, index) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).string_length_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"JSStringIteratorIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to arguments object fields.
    pub unsafe fn for_arguments_length() -> FieldAccess {
        let offset = JSStrictArgumentsObject::LENGTH_OFFSET;
        const { assert!(JSStrictArgumentsObject::LENGTH_OFFSET == JSSloppyArgumentsObject::LENGTH_OFFSET) };
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"ArgumentsLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_arguments_callee() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                JSSloppyArgumentsObject::CALLEE_OFFSET,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::non_internal(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"ArgumentsCallee".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to FixedArray slots.
    pub unsafe fn for_fixed_array_slot(index: usize, write_barrier_kind: WriteBarrierKind) -> FieldAccess {
        let offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index as i32);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                write_barrier_kind,
                c"FixedArraySlot".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_feedback_vector_slot(index: i32) -> FieldAccess {
        let offset = FeedbackVector::offset_of_element_at(index);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"FeedbackVectorSlot".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to PropertyArray slots.
    pub unsafe fn for_property_array_slot(
        index: i32,
        representation: Representation,
        can_optimize_smis: bool,
    ) -> FieldAccess {
        let offset = PropertyArray::offset_of_element_at(index);
        let mut machine_type = MachineType::new();
        let mut write_barrier = WriteBarrierKind::NoWriteBarrier;
        let on = representation.kind();
        match on {
            RepresentationKind::Double | RepresentationKind::HeapObject => {
                machine_type = MachineType::TaggedPointer();
                write_barrier = WriteBarrierKind::PointerWriteBarrier;
            }
            RepresentationKind::Smi
            | RepresentationKind::None
            | RepresentationKind::Tagged
            | RepresentationKind::WasmValue
            | RepresentationKind::NumRepresentations => 'switch: {
                if on == RepresentationKind::Smi {
                    if can_optimize_smis {
                        machine_type = MachineType::TaggedSigned();
                        write_barrier = WriteBarrierKind::NoWriteBarrier;
                        break 'switch;
                    }
                }
                machine_type = MachineType::AnyTagged();
                write_barrier = WriteBarrierKind::FullWriteBarrier;
            }
        }
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                machine_type,
                write_barrier,
                c"PropertyArraySlot".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_weak_fixed_array_slot(index: i32) -> FieldAccess {
        let offset = <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::offset_of_element_at(index);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"WeakFixedArraySlot".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Cell::value() field.
    pub unsafe fn for_cell_value() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(Cell, maybe_value) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"CellValue".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to ScopeInfo flags.
    pub unsafe fn for_scope_info_flags() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(ScopeInfo, flags) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::unsigned32(),
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"ScopeInfoFlags".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Context slots.
    pub unsafe fn for_context_slot(index: usize) -> FieldAccess {
        let offset = Context::offset_of_element_at(index as i32);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"ContextSlot".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Context slots that are known to be pointers.
    pub unsafe fn for_context_slot_known_pointer(index: usize) -> FieldAccess {
        let offset = Context::offset_of_element_at(index as i32);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"ContextSlotKnownPointer".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Context slots that are known to be Smis.
    pub unsafe fn for_context_slot_smi(index: usize) -> FieldAccess {
        let offset = Context::offset_of_element_at(index as i32);
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"Smi".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to FixedArray elements.
    pub unsafe fn for_fixed_array_element() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            FixedArray::offset_of_data_start_fixed_array(),
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        );
        access
    }

    /// Provides access to WeakFixedArray elements.
    pub unsafe fn for_weak_fixed_array_element() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            WeakFixedArray::offset_of_data_start_weak_fixed_array(),
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        );
        access
    }

    /// Provides access to SloppyArgumentsElements elements.
    pub unsafe fn for_sloppy_arguments_elements_mapped_entry() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            SloppyArgumentsElements::offset_of_data_start(),
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        );
        access
    }

    /// statics
    pub unsafe fn for_fixed_array_element_with_kind(kind: ElementsKind) -> ElementAccess {
        let mut access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            FixedArray::offset_of_data_start_fixed_array(),
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        );
        match kind {
            ElementsKind::PACKED_SMI_ELEMENTS => {
                access.type_ = Type::signed_small();
                access.machine_type = MachineType::TaggedSigned();
                access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
            }
            ElementsKind::HOLEY_SMI_ELEMENTS => {
                access.type_ = (*TypeCache::get()).holey_smi;
            }
            ElementsKind::PACKED_ELEMENTS => {
                access.type_ = Type::non_internal();
            }
            ElementsKind::HOLEY_ELEMENTS => {}
            ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                access.type_ = Type::number();
                access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                access.machine_type = MachineType::Float64();
            }
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                access.type_ = Type::number_or_undefined_or_hole();
                access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                access.machine_type = MachineType::Float64();
            }
            _ => {
                unreachable!();
            }
        }
        access
    }

    /// Provides access to FixedDoubleArray elements.
    pub unsafe fn for_fixed_double_array_element() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            FixedDoubleArray::offset_of_data_start(),
            (*TypeCache::get()).float64,
            MachineType::Float64(),
            WriteBarrierKind::NoWriteBarrier,
        );
        access
    }

    /// Provides access to EnumCache::keys() field.
    pub unsafe fn for_enum_cache_keys() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(EnumCache, keys) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"EnumCacheKeys".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to EnumCache::indices() field.
    pub unsafe fn for_enum_cache_indices() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(EnumCache, indices) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::PointerWriteBarrier,
                c"EnumCacheIndices".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to Fixed{type}TypedArray and External{type}Array elements.
    pub unsafe fn for_typed_array_element(type_: ExternalArrayType, is_external: bool) -> ElementAccess {
        let taggedness: BaseTaggedness =
            if is_external { BaseTaggedness::UntaggedBase } else { BaseTaggedness::TaggedBase };
        let header_size: i32 = if is_external { 0 } else { ByteArray::offset_of_data_start() };
        match type_ {
            EXTERNAL_INT8_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::signed32(),
                    MachineType::Int8(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_UINT8_ARRAY | EXTERNAL_UINT8_CLAMPED_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::unsigned32(),
                    MachineType::Uint8(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_INT16_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::signed32(),
                    MachineType::Int16(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_UINT16_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::unsigned32(),
                    MachineType::Uint16(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_INT32_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::signed32(),
                    MachineType::Int32(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_UINT32_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::unsigned32(),
                    MachineType::Uint32(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_FLOAT16_ARRAY => {
                // Accesses to Float16Array use float16 raw bits because spotty native
                // fp16 support across architectures. See
                // MachineRepresentation::Float16RawBits, which is used during simplified
                // lowering to insert the correct conversions.
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::number(),
                    MachineType::Uint16(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_FLOAT32_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::number(),
                    MachineType::Float32(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_FLOAT64_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::number(),
                    MachineType::Float64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_BIGINT64_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::signed_bigint64(),
                    MachineType::Int64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            EXTERNAL_BIG_UINT64_ARRAY => {
                let access = ElementAccess::new(
                    taggedness,
                    header_size,
                    Type::unsigned_bigint64(),
                    MachineType::Uint64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                return access;
            }
            _ => {}
        }
        unreachable!()
    }

    /// Provides access to the for-in cache array.
    pub unsafe fn for_js_for_in_cache_array_element(mode: ForInMode) -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            FixedArray::offset_of_data_start_fixed_array(),
            if matches!(mode, ForInMode::Generic) { Type::string() } else { Type::internalized_string() },
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        );
        access
    }

    /// Provides access to HashTable fields.
    pub unsafe fn for_hash_table_base_number_of_elements() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(HashTableBase::NUMBER_OF_ELEMENTS_INDEX),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"HashTableBaseNumberOfElements".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_hash_table_base_number_of_deleted_element() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX
                ),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"HashTableBaseNumberOfDeletedElement".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_hash_table_base_capacity() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(HashTableBase::CAPACITY_INDEX),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"HashTableBaseCapacity".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to OrderedHashMapOrSet fields.
    pub unsafe fn for_ordered_hash_map_or_set_next_table() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                OrderedHashTable::<OrderedHashMap, 2>::next_table_offset::<{ OrderedHashMap::PREFIX_SIZE }>(),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::AnyTagged(),
                WriteBarrierKind::FullWriteBarrier,
                c"OrderedHashMapOrSetNextTable".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_ordered_hash_map_or_set_number_of_buckets() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets_offset::<{ OrderedHashMap::PREFIX_SIZE }>(),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).fixed_array_length_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"OrderedHashMapOrSetNumberOfBuckets".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_ordered_hash_map_or_set_number_of_deleted_elements() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<
                    { OrderedHashMap::PREFIX_SIZE },
                >(),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).fixed_array_length_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"OrderedHashMapOrSetNumberOfDeletedElements".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_ordered_hash_map_or_set_number_of_elements() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).fixed_array_length_type,
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"OrderedHashMapOrSetNumberOfElements".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to OrderedHashMap elements.
    pub unsafe fn for_ordered_hash_map_entry_value() -> ElementAccess {
        let access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset()
                .wrapping_add(OrderedHashMap::VALUE_OFFSET * TAGGED_SIZE),
            Type::any(),
            MachineType::AnyTagged(),
            WriteBarrierKind::FullWriteBarrier,
        );
        access
    }

    /// Provides access to Dictionary fields.
    pub unsafe fn for_dictionary_next_enumeration_index() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(NEXT_ENUMERATION_INDEX_INDEX),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"DictionaryNextEnumerationIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_dictionary_object_hash_index() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::OBJECT_HASH_INDEX
                ),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"DictionaryObjectHashIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to NameDictionary fields.
    pub unsafe fn for_name_dictionary_flags_index() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(NameDictionary::FLAGS_INDEX),
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::signed_small(),
                MachineType::TaggedSigned(),
                WriteBarrierKind::NoWriteBarrier,
                c"NameDictionaryFlagsIndex".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to FeedbackCell fields.
    pub unsafe fn for_feedback_cell_interrupt_budget() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FeedbackCell, interrupt_budget) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"FeedbackCellInterruptBudget".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_feedback_cell_dispatch_handle_no_write_barrier() -> FieldAccess {
        // Dispatch handles in FeedbackCells are effectively const-after-init and so
        // they are marked as NoWriteBarrier here (because the fields will not be
        // written to).
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FeedbackCell, dispatch_handle) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"FeedbackCellDispatchHandle".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    /// Provides access to a FeedbackVector fields.
    pub unsafe fn for_feedback_vector_invocation_count() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FeedbackVector, invocation_count) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).int32,
                MachineType::Int32(),
                WriteBarrierKind::NoWriteBarrier,
                c"FeedbackVectorInvocationCount".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_feedback_vector_flags() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FeedbackVector, flags) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*TypeCache::get()).uint16,
                MachineType::Uint16(),
                WriteBarrierKind::NoWriteBarrier,
                c"FeedbackVectorFlags".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_feedback_vector_closure_feedback_cell_array() -> FieldAccess {
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(FeedbackVector, closure_feedback_cell_array) as i32,
                MaybeHandle::<Name>::from_handle::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                Type::any(),
                MachineType::TaggedPointer(),
                WriteBarrierKind::FullWriteBarrier,
                c"FeedbackVectorClosureFeedbackCellArray".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *access
    }

    pub unsafe fn for_wasm_array_length() -> FieldAccess {
        rt::local!(
            v = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset_of!(WasmArray, length) as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"WasmArrayLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *v
    }

    pub unsafe fn for_wasm_dispatch_table_length() -> FieldAccess {
        rt::local!(
            v = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                WasmDispatchTable::LENGTH_OFFSET as i32,
                MaybeHandle::<Name>::new(),
                OptionalRef::<MapRef>::new(),
                Type::other_internal(),
                MachineType::Uint32(),
                WriteBarrierKind::NoWriteBarrier,
                c"WasmDispatchTableLength".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        *v
    }
}
