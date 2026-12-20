// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/access-builder.cc, src/compiler/access-builder.h

use crate::include::v8_internal::{kExternalPointerNullTag, kExternalStringResourceDataTag, kFastApiExternalTypeTag};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{
    ExternalArrayType, kExternalBigInt64Array, kExternalBigUint64Array, kExternalFloat16Array, kExternalFloat32Array,
    kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array, kExternalInt8Array, kExternalUint16Array,
    kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray, kTaggedSize,
};
use crate::src::compiler::globals::{BaseTaggedness, kTaggedBase, kUntaggedBase};
use crate::src::compiler::heap_refs::{MapRef, OptionalRef};
use crate::src::compiler::js_operator::{ForInMode, for_in_mode};
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kFullWriteBarrier, kNoWriteBarrier, kPointerWriteBarrier, kTrustedPointerWriteBarrier,
};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{BaseNameDictionary, NameDictionary, NameDictionaryShape, kNextEnumerationIndexIndex};
use crate::src::objects::elements_kind::{
    ElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, IsDoubleElementsKind, IsFastElementsKind,
    PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
};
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
    JSDate, JSDate_FieldIndex, JSExternalObject, JSIteratorResult, JSObject, JSPrimitiveWrapper, JSStringIterator,
};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashTable};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::Representation;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ConsString, ExternalString, SeqOneByteString, SeqTwoByteString, SlicedString, String_, ThinString,
};
use crate::src::objects::union::MaybeObject;
use crate::src::sandbox::trusted_pointer_tag::{kRegExpDataTrustedPointerTag, kTrustedPointerNullTag};
use crate::src::wasm::wasm_objects::{WasmArray, WasmDispatchTable};
use rt::offset_of;

impl AccessBuilder {
    // ===========================================================================
    // Access to external values (based on external references).

    /// Provides access to an IntPtr field identified by an external reference.
    pub unsafe fn ForExternalIntPtr() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kUntaggedBase,
            0,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::IntPtr(),
            kNoWriteBarrier,
            c"ExternalIntPtr".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    // ===========================================================================
    // Access to heap object fields and elements (based on tagged pointer).

    /// Provides access to HeapObject::map() field.
    pub unsafe fn ForMap(
        write_barrier: WriteBarrierKind,
        shared_base: StrongAlias<SharedFlagTag, bool>,
    ) -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(HeapObject, map_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::MapInHeader(),
            write_barrier,
            c"Map".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).shared_base = shared_base;
        *access
    }

    /// Provides access to HeapNumber::value() field.
    pub unsafe fn ForHeapNumberValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(HeapNumber, value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFloat64,
            MachineType::Float64(),
            kNoWriteBarrier,
            c"HeapNumberValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to ContextCell fields.
    pub unsafe fn ForContextCellState() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ContextCell, state_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"ForContextCellState".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForContextCellTaggedValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ContextCell, tagged_value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"ForContextCellTaggedValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForContextCellInt32Value() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ContextCell, double_value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"ForContextCellInt32Value".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForContextCellFloat64Value() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ContextCell, double_value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFloat64,
            MachineType::Float64(),
            kNoWriteBarrier,
            c"ContextCellFloat64Value".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to HeapNumber::value() and Oddball::to_number_raw() fields.
    /// This is the same as ForHeapNumberValue, except it documents (and static
    /// asserts) that both inputs are valid.
    pub unsafe fn ForHeapNumberOrOddballValue() -> FieldAccess {
        const { assert!(offset_of!(HeapNumber, value_) as i32 as usize == offset_of!(Oddball, to_number_raw_)) };
        Self::ForHeapNumberValue()
    }

    /// Provides access to BigInt's bit field.
    pub unsafe fn ForBigIntBitfield() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(BigInt, base.bitfield_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"BigIntBitfield".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to BigInt's least significant digit on 64 bit
    /// architectures. Do not use this on 32 bit architectures.
    pub unsafe fn ForBigIntLeastSignificantDigit64() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            BigIntBase::OffsetOfDataStart_BigInt(),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kBigUint64,
            MachineType::Uint64(),
            kNoWriteBarrier,
            c"BigIntLeastSignificantDigit64".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSObject::properties() field.
    pub unsafe fn ForJSObjectPropertiesOrHash() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSObjectPropertiesOrHash".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSObject::properties() field for known pointers.
    pub unsafe fn ForJSObjectPropertiesOrHashKnownPointer() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSObjectPropertiesOrHashKnownPointer".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSObject::elements() field.
    pub unsafe fn ForJSObjectElements() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSObject, elements_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Internal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSObjectElements".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSObject inobject property fields.
    pub unsafe fn ForJSObjectInObjectProperty(map: MapRef, index: i32, machine_type: MachineType) -> FieldAccess {
        let offset = MapRef::GetInObjectPropertyOffset(&raw const map, index);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            machine_type,
            kFullWriteBarrier,
            c"JSObjectInObjectProperty".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForJSObjectOffset(offset: i32, write_barrier_kind: WriteBarrierKind) -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            write_barrier_kind,
            c"JSObjectOffset".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSCollecton::table() field.
    pub unsafe fn ForJSCollectionTable() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSCollection, table_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSCollectionTable".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSWeakCollection::table() field
    /// (an EphemeronHashTable for JSWeakMap/JSWeakSet).
    pub unsafe fn ForJSWeakCollectionTable() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSWeakCollection, table_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSWeakCollectionTable".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSCollectionIterator::table() field.
    pub unsafe fn ForJSCollectionIteratorTable() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSCollectionIterator, table_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSCollectionIteratorTable".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSCollectionIterator::index() field.
    pub unsafe fn ForJSCollectionIteratorIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSCollectionIterator, index_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFixedArrayLengthType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"JSCollectionIteratorIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to an ExternalPointer through the JSExternalObject::value()
    /// field.
    pub unsafe fn ForJSExternalObjectValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSExternalObject, value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::ExternalPointer(),
            MachineType::Pointer(),
            kNoWriteBarrier,
            c"JSExternalObjectValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kFastApiExternalTypeTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSExternalObject::value() field.
    pub unsafe fn ForJSExternalObjectPointerHandle() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSExternalObject, value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint32,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"JSExternalObjectPointerHandle".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSFunction::prototype_or_initial_map() field.
    pub unsafe fn ForJSFunctionPrototypeOrInitialMap() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSFunctionWithPrototype, prototype_or_initial_map_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSFunctionPrototypeOrInitialMap".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSFunction::context() field.
    pub unsafe fn ForJSFunctionContext() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSFunction, context_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Internal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSFunctionContext".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSFunction::shared() field.
    pub unsafe fn ForJSFunctionSharedFunctionInfo() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSFunction, shared_function_info_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSFunctionSharedFunctionInfo".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSFunction::feedback_cell() field.
    pub unsafe fn ForJSFunctionFeedbackCell() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSFunction, feedback_cell_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Internal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSFunctionFeedbackCell".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        // The feedback cell is only set when the JSFunction is allocated, so treat
        // it as const.
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSFunction::dispatch_handle() field.
    pub unsafe fn ForJSFunctionDispatchHandleNoWriteBarrier() -> FieldAccess {
        // We currently don't require write barriers when writing dispatch handles of
        // JSFunctions because they are loaded from the function's FeedbackCell and
        // so must already be reachable. If this ever changes, we'll need to
        // implement write barrier support for dispatch handles in generated code.
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSFunction, dispatch_handle_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"JSFunctionDispatchHandle".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSBoundFunction::bound_target_function() field.
    pub unsafe fn ForJSBoundFunctionBoundTargetFunction() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSBoundFunction, bound_target_function_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Callable(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSBoundFunctionBoundTargetFunction".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSBoundFunction::bound_this() field.
    pub unsafe fn ForJSBoundFunctionBoundThis() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSBoundFunction, bound_this_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSBoundFunctionBoundThis".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSBoundFunction::bound_arguments() field.
    pub unsafe fn ForJSBoundFunctionBoundArguments() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSBoundFunction, bound_arguments_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Internal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSBoundFunctionBoundArguments".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::context() field.
    pub unsafe fn ForJSGeneratorObjectContext() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, context_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Internal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSGeneratorObjectContext".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::function() field.
    pub unsafe fn ForJSGeneratorObjectFunction() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, function_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::CallableFunction(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSGeneratorObjectFunction".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::receiver() field.
    pub unsafe fn ForJSGeneratorObjectReceiver() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, receiver_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSGeneratorObjectReceiver".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::continuation() field.
    pub unsafe fn ForJSGeneratorObjectContinuation() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, continuation_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"JSGeneratorObjectContinuation".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::input_or_debug_pos() field.
    pub unsafe fn ForJSGeneratorObjectInputOrDebugPos() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSGeneratorObjectInputOrDebugPos".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::parameters_and_registers() field.
    pub unsafe fn ForJSGeneratorObjectParametersAndRegisters() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Internal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSGeneratorObjectParametersAndRegisters".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSGeneratorObject::resume_mode() field.
    pub unsafe fn ForJSGeneratorObjectResumeMode() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"JSGeneratorObjectResumeMode".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSAsyncFunctionObject::promise() field.
    pub unsafe fn ForJSAsyncFunctionObjectPromise() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::OtherObject(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSAsyncFunctionObjectPromise".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSAsyncFunctionObject::await_resolve_closure() field.
    pub unsafe fn ForJSAsyncFunctionObjectAwaitResolveClosure() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSAsyncFunctionObjectAwaitResolveClosure".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSAsyncFunctionObject::await_reject_closure() field.
    pub unsafe fn ForJSAsyncFunctionObjectAwaitRejectClosure() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSAsyncFunctionObjectAwaitRejectClosure".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSAsyncGeneratorObject::queue() field.
    pub unsafe fn ForJSAsyncGeneratorObjectQueue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSAsyncGeneratorObject, queue_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSAsyncGeneratorObjectQueue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSAsyncGeneratorObject::is_awaiting() field.
    pub unsafe fn ForJSAsyncGeneratorObjectIsAwaiting() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSAsyncGeneratorObject, is_awaiting_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"JSAsyncGeneratorObjectIsAwaiting".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSArray::length() field.
    pub unsafe fn ForJSArrayLength_ElementsKind(elements_kind: ElementsKind) -> FieldAccess {
        let type_cache = TypeCache::Get();
        let mut access = Self::ForJSArrayLength();
        if IsDoubleElementsKind(elements_kind) {
            access.type_ = (*type_cache).kFixedDoubleArrayLengthType;
            access.machine_type = MachineType::TaggedSigned();
            access.write_barrier_kind = kNoWriteBarrier;
        } else if IsFastElementsKind(elements_kind) {
            access.type_ = (*type_cache).kFixedArrayLengthType;
            access.machine_type = MachineType::TaggedSigned();
            access.write_barrier_kind = kNoWriteBarrier;
        }
        access
    }

    pub unsafe fn ForJSArrayLength() -> FieldAccess {
        let type_cache = TypeCache::Get();
        {
            rt::local!(v_1, FieldAccess);
            FieldAccess::ctor(
                v_1,
                kTaggedBase,
                offset_of!(JSArray, length_) as i32,
                MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
                OptionalRef::<MapRef>::new(),
                (*type_cache).kJSArrayLengthType,
                MachineType::AnyTagged(),
                kFullWriteBarrier,
                c"JSArrayLength".as_ptr(),
                ConstFieldInfo::None_(),
                false,
                kExternalPointerNullTag,
                kTrustedPointerNullTag,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
            *v_1
        }
    }

    /// Provides access to JSArrayBuffer::bit_field() field.
    pub unsafe fn ForJSArrayBufferBitField() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayBuffer, bit_field_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint8,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"JSArrayBufferBitField".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSArrayBuffer::byteLength() field.
    pub unsafe fn ForJSArrayBufferByteLength() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayBuffer, raw_byte_length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kJSArrayBufferByteLengthType,
            MachineType::UintPtr(),
            kNoWriteBarrier,
            c"JSArrayBufferByteLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_bounded_size_access = true;
        *access
    }

    /// Provides access to JSArrayBufferView::buffer() field.
    pub unsafe fn ForJSArrayBufferViewBuffer() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSArrayBufferViewBuffer".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to JSArrayBufferView::byteLength() field.
    pub unsafe fn ForJSArrayBufferViewByteLength() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayBufferView, raw_byte_length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kJSArrayBufferViewByteLengthType,
            MachineType::UintPtr(),
            kNoWriteBarrier,
            c"JSArrayBufferViewByteLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_bounded_size_access = true;
        *access
    }

    /// Provides access to JSArrayBufferView::byteOffset() field.
    pub unsafe fn ForJSArrayBufferViewByteOffset() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayBufferView, raw_byte_offset_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kJSArrayBufferViewByteOffsetType,
            MachineType::UintPtr(),
            kNoWriteBarrier,
            c"JSArrayBufferViewByteOffset".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_bounded_size_access = true;
        *access
    }

    /// Provides access to JSArrayBufferView::bitfield() field
    pub unsafe fn ForJSArrayBufferViewBitField() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayBufferView, bit_field_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint32,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"JSArrayBufferViewBitField".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSTypedArray::base_pointer() field.
    pub unsafe fn ForJSTypedArrayBasePointer() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSTypedArrayBasePointer".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSTypedArray::external_pointer() field.
    pub unsafe fn ForJSTypedArrayExternalPointer() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSTypedArray, external_pointer_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SandboxedPointer(),
            MachineType::SandboxedPointer(),
            kNoWriteBarrier,
            c"JSTypedArrayExternalPointer".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSDataView::data_pointer() field.
    pub unsafe fn ForJSDataViewDataPointer() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSDataViewOrRabGsabDataView, data_pointer_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SandboxedPointer(),
            MachineType::SandboxedPointer(),
            kNoWriteBarrier,
            c"JSDataViewDataPointer".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSDate::value() field.
    pub unsafe fn ForJSDateValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSDate, value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kJSDateValueType,
            MachineType::Float64(),
            kNoWriteBarrier,
            c"JSDateValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSDate fields.
    pub unsafe fn ForJSDateField(index: JSDate_FieldIndex) -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            (offset_of!(JSDate, year_) as i32).wrapping_add((index as i32).wrapping_mul(kTaggedSize)),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            *(&raw const (*TypeCache::Get()).kJSDateFields as *const Type).offset(index as isize),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSDateField".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSIteratorResult::done() field.
    pub unsafe fn ForJSIteratorResultDone() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            JSIteratorResult::kDoneOffset as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSIteratorResultDone".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSIteratorResult::value() field.
    pub unsafe fn ForJSIteratorResultValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            JSIteratorResult::kValueOffset as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSIteratorResultValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForJSPrimitiveWrapperValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSPrimitiveWrapper, value_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSPrimitiveWrapperValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSRegExp::data() field.
    pub unsafe fn ForJSRegExpData() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSRegExp, data_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TrustedPointer(),
            kTrustedPointerWriteBarrier,
            c"JSRegExpData".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kRegExpDataTrustedPointerTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSRegExp::flags() field.
    pub unsafe fn ForJSRegExpFlags() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSRegExp, flags_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSRegExpFlags".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSRegExp::last_index() field.
    pub unsafe fn ForJSRegExpLastIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            JSRegExp::kLastIndexOffset,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSRegExpLastIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to FixedArray::length() field.
    /// TODO(dmercadier): get rid of ForFixedArrayLengthLegacy once we get rid of
    /// Turbofan. It's currently only used to make Turbofan's escape analysis
    /// happy.
    pub unsafe fn ForFixedArrayLengthLegacy() -> FieldAccess {
        // TF escape analysis expects all slots to be aligned to kTaggedSize,
        // therefore we store length+padding as a single 64-bit value when pointer
        // compression is disabled on 64-bit little-endian architectures.
        // On big-endian, we use Uint32 to access the uint32_t
        // length_ field directly.
        // TAGGED_SIZE_8_BYTES && !V8_TARGET_BIG_ENDIAN
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FixedArray, base.base.length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFixedArrayLengthType,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"FixedArrayLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    pub unsafe fn ForFixedArrayLength() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FixedArray, base.base.length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFixedArrayLengthType,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"FixedArrayLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to Context::length() field.
    pub unsafe fn ForContextLength() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Context, length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kContextLengthType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"ContextLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to WeakFixedArray::length() field.
    pub unsafe fn ForWeakFixedArrayLength() -> FieldAccess {
        // TF escape analysis expects all slots to be aligned to kTaggedSize,
        // therefore we store length+padding as a single 64-bit value when pointer
        // compression is disabled on 64-bit little-endian architectures.
        // On big-endian, we use Uint32 to access the uint32_t
        // length_ field directly.
        // TAGGED_SIZE_8_BYTES && !V8_TARGET_BIG_ENDIAN
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(WeakFixedArray, base.base.length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kWeakFixedArrayLengthType,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"WeakFixedArrayLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to SloppyArgumentsElements::context() field.
    pub unsafe fn ForSloppyArgumentsElementsContext() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(SloppyArgumentsElements, context_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"SloppyArgumentsElementsContext".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to SloppyArgumentsElements::arguments() field.
    pub unsafe fn ForSloppyArgumentsElementsArguments() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(SloppyArgumentsElements, arguments_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"SloppyArgumentsElementsArguments".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to PropertyArray::length() field.
    pub unsafe fn ForPropertyArrayLengthAndHash() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(PropertyArray, length_and_hash_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"PropertyArrayLengthAndHash".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to DescriptorArray::enum_cache() field.
    pub unsafe fn ForDescriptorArrayEnumCache() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"DescriptorArrayEnumCache".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Map::bit_field() byte.
    pub unsafe fn ForMapBitField() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, bit_field_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint8,
            MachineType::Uint8(),
            kNoWriteBarrier,
            c"MapBitField".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Map::bit_field2() byte.
    pub unsafe fn ForMapBitField2() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, bit_field2_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint8,
            MachineType::Uint8(),
            kNoWriteBarrier,
            c"MapBitField2".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Map::bit_field3() field.
    pub unsafe fn ForMapBitField3() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, bit_field3_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"MapBitField3".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Map::descriptors() field.
    pub unsafe fn ForMapDescriptors() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, instance_descriptors_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"MapDescriptors".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Map::instance_type() field.
    pub unsafe fn ForMapInstanceType() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, instance_type_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint16,
            MachineType::Uint16(),
            kNoWriteBarrier,
            c"MapInstanceType".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to Map::prototype() field.
    pub unsafe fn ForMapPrototype() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, prototype_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"MapPrototype".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Map::native_context() field.
    pub unsafe fn ForMapNativeContext() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"MapNativeContext".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Module::regular_exports() field.
    pub unsafe fn ForModuleRegularExports() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(SourceTextModule, regular_exports_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"ModuleRegularExports".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Module::regular_imports() field.
    pub unsafe fn ForModuleRegularImports() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(SourceTextModule, regular_imports_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"ModuleRegularImports".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Name::raw_hash_field() field.
    pub unsafe fn ForNameRawHashField() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Name, raw_hash_field_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Unsigned32(),
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"NameRawHashField".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to String::length() field.
    pub unsafe fn ForStringLength() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(String_, length_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kStringLengthType,
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"StringLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to ConsString::first() field.
    pub unsafe fn ForConsStringFirst() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ConsString, first_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::String_(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"ConsStringFirst".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        // Not immutable since flattening can mutate.
        (*access).is_immutable = false;
        *access
    }

    /// Provides access to ConsString::second() field.
    pub unsafe fn ForConsStringSecond() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ConsString, second_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::String_(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"ConsStringSecond".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        // Not immutable since flattening can mutate.
        (*access).is_immutable = false;
        *access
    }

    /// Provides access to ThinString::actual() field.
    pub unsafe fn ForThinStringActual() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ThinString, actual_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::String_(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"ThinStringActual".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to SlicedString::offset() field.
    pub unsafe fn ForSlicedStringOffset() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(SlicedString, offset_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"SlicedStringOffset".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to SlicedString::parent() field.
    pub unsafe fn ForSlicedStringParent() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(SlicedString, parent_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::String_(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"SlicedStringParent".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        (*access).is_immutable = true;
        *access
    }

    /// Provides access to ExternalString::resource_data() field.
    pub unsafe fn ForExternalStringResourceData() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ExternalString, resource_data_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::ExternalPointer(),
            MachineType::Pointer(),
            kNoWriteBarrier,
            c"ExternalStringResourceData".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalStringResourceDataTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to SeqOneByteString characters.
    pub unsafe fn ForSeqOneByteStringCharacter() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            SeqOneByteString::OffsetOfDataStart_SeqOneByteString(),
            (*TypeCache::Get()).kUint8,
            MachineType::Uint8(),
            kNoWriteBarrier,
        );
        access
    }

    /// Provides access to SeqTwoByteString characters.
    pub unsafe fn ForSeqTwoByteStringCharacter() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString(),
            (*TypeCache::Get()).kUint16,
            MachineType::Uint16(),
            kNoWriteBarrier,
        );
        access
    }

    /// Provides access to JSArrayIterator::iterated_object() field.
    pub unsafe fn ForJSArrayIteratorIteratedObject() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayIterator, iterated_object_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Receiver(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSArrayIteratorIteratedObject".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSArrayIterator::next_index() field.
    pub unsafe fn ForJSArrayIteratorNextIndex() -> FieldAccess {
        // In generic case, cap to 2^53-1 (per ToLength() in spec) via
        // kPositiveSafeInteger
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayIterator, next_index_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kPositiveSafeInteger,
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"JSArrayIteratorNextIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSArrayIterator::kind() field.
    pub unsafe fn ForJSArrayIteratorKind() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSArrayIterator, kind_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kJSArrayIteratorKindType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"JSArrayIteratorKind".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSStringIterator::string() field.
    pub unsafe fn ForJSStringIteratorString() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSStringIterator, string_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::String_(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"JSStringIteratorString".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to JSStringIterator::index() field.
    pub unsafe fn ForJSStringIteratorIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(JSStringIterator, index_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kStringLengthType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"JSStringIteratorIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to arguments object fields.
    pub unsafe fn ForArgumentsLength() -> FieldAccess {
        let offset = JSStrictArgumentsObject::kLengthOffset;
        const { assert!(JSStrictArgumentsObject::kLengthOffset == JSSloppyArgumentsObject::kLengthOffset) };
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"ArgumentsLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForArgumentsCallee() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            JSSloppyArgumentsObject::kCalleeOffset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::NonInternal(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"ArgumentsCallee".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to FixedArray slots.
    pub unsafe fn ForFixedArraySlot(index: usize, write_barrier_kind: WriteBarrierKind) -> FieldAccess {
        let offset = <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(index as i32);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            write_barrier_kind,
            c"FixedArraySlot".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForFeedbackVectorSlot(index: i32) -> FieldAccess {
        let offset = FeedbackVector::OffsetOfElementAt(index);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"FeedbackVectorSlot".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to PropertyArray slots.
    pub unsafe fn ForPropertyArraySlot(
        index: i32,
        representation: Representation,
        can_optimize_smis: bool,
    ) -> FieldAccess {
        let offset = PropertyArray::OffsetOfElementAt(index);
        let mut machine_type = MachineType::new();
        let mut write_barrier: WriteBarrierKind = 0;
        let on_1 = representation.kind();
        match on_1 {
            Representation::kDouble | Representation::kHeapObject => {
                machine_type = MachineType::TaggedPointer();
                write_barrier = kPointerWriteBarrier;
            }
            Representation::kSmi
            | Representation::kNone
            | Representation::kTagged
            | Representation::kWasmValue
            | Representation::kNumRepresentations => 'switch: {
                if on_1 == Representation::kSmi {
                    if can_optimize_smis {
                        machine_type = MachineType::TaggedSigned();
                        write_barrier = kNoWriteBarrier;
                        break 'switch;
                    }
                }
                machine_type = MachineType::AnyTagged();
                write_barrier = kFullWriteBarrier;
            }
            _ => {}
        }
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            machine_type,
            write_barrier,
            c"PropertyArraySlot".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForWeakFixedArraySlot(index: i32) -> FieldAccess {
        let offset = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_OffsetOfElementAt_i32_91caf(index);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"WeakFixedArraySlot".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Cell::value() field.
    pub unsafe fn ForCellValue() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(Cell, maybe_value_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"CellValue".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to ScopeInfo flags.
    pub unsafe fn ForScopeInfoFlags() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(ScopeInfo, flags_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Unsigned32(),
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"ScopeInfoFlags".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Context slots.
    pub unsafe fn ForContextSlot(index: usize) -> FieldAccess {
        let offset = Context::OffsetOfElementAt(index as i32);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"ContextSlot".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Context slots that are known to be pointers.
    pub unsafe fn ForContextSlotKnownPointer(index: usize) -> FieldAccess {
        let offset = Context::OffsetOfElementAt(index as i32);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"ContextSlotKnownPointer".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Context slots that are known to be Smis.
    pub unsafe fn ForContextSlotSmi(index: usize) -> FieldAccess {
        let offset = Context::OffsetOfElementAt(index as i32);
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"Smi".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to FixedArray elements.
    pub unsafe fn ForFixedArrayElement() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            FixedArray::OffsetOfDataStart_FixedArray(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        );
        access
    }

    /// Provides access to WeakFixedArray elements.
    pub unsafe fn ForWeakFixedArrayElement() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            WeakFixedArray::OffsetOfDataStart_WeakFixedArray(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        );
        access
    }

    /// Provides access to SloppyArgumentsElements elements.
    pub unsafe fn ForSloppyArgumentsElementsMappedEntry() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            SloppyArgumentsElements::OffsetOfDataStart_SloppyArgumentsElements(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        );
        access
    }

    /// statics
    pub unsafe fn ForFixedArrayElement_ElementsKind(kind: ElementsKind) -> ElementAccess {
        let mut access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            FixedArray::OffsetOfDataStart_FixedArray(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        );
        match kind {
            PACKED_SMI_ELEMENTS => {
                access.type_ = Type::SignedSmall();
                access.machine_type = MachineType::TaggedSigned();
                access.write_barrier_kind = kNoWriteBarrier;
            }
            HOLEY_SMI_ELEMENTS => {
                access.type_ = (*TypeCache::Get()).kHoleySmi;
            }
            PACKED_ELEMENTS => {
                access.type_ = Type::NonInternal();
            }
            HOLEY_ELEMENTS => {}
            PACKED_DOUBLE_ELEMENTS => {
                access.type_ = Type::Number();
                access.write_barrier_kind = kNoWriteBarrier;
                access.machine_type = MachineType::Float64();
            }
            HOLEY_DOUBLE_ELEMENTS => {
                access.type_ = Type::NumberOrUndefinedOrHole();
                access.write_barrier_kind = kNoWriteBarrier;
                access.machine_type = MachineType::Float64();
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        access
    }

    /// Provides access to FixedDoubleArray elements.
    pub unsafe fn ForFixedDoubleArrayElement() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            FixedDoubleArray::OffsetOfDataStart_FixedDoubleArray(),
            (*TypeCache::Get()).kFloat64,
            MachineType::Float64(),
            kNoWriteBarrier,
        );
        access
    }

    /// Provides access to EnumCache::keys() field.
    pub unsafe fn ForEnumCacheKeys() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(EnumCache, keys_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"EnumCacheKeys".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to EnumCache::indices() field.
    pub unsafe fn ForEnumCacheIndices() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(EnumCache, indices_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::TaggedPointer(),
            kPointerWriteBarrier,
            c"EnumCacheIndices".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to Fixed{type}TypedArray and External{type}Array elements.
    pub unsafe fn ForTypedArrayElement(type_: ExternalArrayType, is_external: bool) -> ElementAccess {
        let taggedness: BaseTaggedness = if is_external { kUntaggedBase } else { kTaggedBase };
        let header_size: i32 = if is_external { 0 } else { ByteArray::OffsetOfDataStart_ByteArray() };
        match type_ {
            kExternalInt8Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Signed32(),
                    MachineType::Int8(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalUint8Array | kExternalUint8ClampedArray => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Unsigned32(),
                    MachineType::Uint8(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalInt16Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Signed32(),
                    MachineType::Int16(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalUint16Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Unsigned32(),
                    MachineType::Uint16(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalInt32Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Signed32(),
                    MachineType::Int32(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalUint32Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Unsigned32(),
                    MachineType::Uint32(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalFloat16Array => {
                // Accesses to Float16Array use float16 raw bits because spotty native
                // fp16 support across architectures. See
                // MachineRepresentation::kFloat16RawBits, which is used during simplified
                // lowering to insert the correct conversions.
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Number(),
                    MachineType::Uint16(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalFloat32Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Number(),
                    MachineType::Float32(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalFloat64Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::Number(),
                    MachineType::Float64(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalBigInt64Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::SignedBigInt64(),
                    MachineType::Int64(),
                    kNoWriteBarrier,
                );
                return access;
            }
            kExternalBigUint64Array => {
                let access = ElementAccess::new_BaseTaggedness(
                    taggedness,
                    header_size,
                    Type::UnsignedBigInt64(),
                    MachineType::Uint64(),
                    kNoWriteBarrier,
                );
                return access;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Provides access to the for-in cache array.
    pub unsafe fn ForJSForInCacheArrayElement(mode: ForInMode) -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            FixedArray::OffsetOfDataStart_FixedArray(),
            if mode == for_in_mode::kGeneric { Type::String_() } else { Type::InternalizedString() },
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        );
        access
    }

    /// Provides access to HashTable fields.
    pub unsafe fn ForHashTableBaseNumberOfElements() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                HashTableBase::kNumberOfElementsIndex,
            ),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"HashTableBaseNumberOfElements".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForHashTableBaseNumberOfDeletedElement() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                HashTableBase::kNumberOfDeletedElementsIndex,
            ),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"HashTableBaseNumberOfDeletedElement".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForHashTableBaseCapacity() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(HashTableBase::kCapacityIndex),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"HashTableBaseCapacity".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to OrderedHashMapOrSet fields.
    pub unsafe fn ForOrderedHashMapOrSetNextTable() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            OrderedHashTable::<OrderedHashMap, 2>::NextTableOffset::<{ OrderedHashMap::kPrefixSize }>(),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
            c"OrderedHashMapOrSetNextTable".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForOrderedHashMapOrSetNumberOfBuckets() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBucketsOffset::<{ OrderedHashMap::kPrefixSize }>(),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFixedArrayLengthType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"OrderedHashMapOrSetNumberOfBuckets".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForOrderedHashMapOrSetNumberOfDeletedElements() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFixedArrayLengthType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"OrderedHashMapOrSetNumberOfDeletedElements".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForOrderedHashMapOrSetNumberOfElements() -> FieldAccess {
        // TODO(turbofan): This will be redundant with the HashTableBase
        // methods above once the hash table unification is done.
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kFixedArrayLengthType,
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"OrderedHashMapOrSetNumberOfElements".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to OrderedHashMap elements.
    pub unsafe fn ForOrderedHashMapEntryValue() -> ElementAccess {
        let access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            OrderedHashTable::<OrderedHashMap, 2>::HashTableStartOffset()
                .wrapping_add(OrderedHashMap::kValueOffset * kTaggedSize),
            Type::Any(),
            MachineType::AnyTagged(),
            kFullWriteBarrier,
        );
        access
    }

    /// Provides access to Dictionary fields.
    pub unsafe fn ForDictionaryNextEnumerationIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(kNextEnumerationIndexIndex),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"DictionaryNextEnumerationIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForDictionaryObjectHashIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                BaseNameDictionary::<NameDictionary, NameDictionaryShape>::internal_kObjectHashIndex_7dd9c,
            ),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"DictionaryObjectHashIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to NameDictionary fields.
    pub unsafe fn ForNameDictionaryFlagsIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(NameDictionary::kFlagsIndex),
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::SignedSmall(),
            MachineType::TaggedSigned(),
            kNoWriteBarrier,
            c"NameDictionaryFlagsIndex".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to FeedbackCell fields.
    pub unsafe fn ForFeedbackCellInterruptBudget() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FeedbackCell, interrupt_budget_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"FeedbackCellInterruptBudget".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForFeedbackCellDispatchHandleNoWriteBarrier() -> FieldAccess {
        // Dispatch handles in FeedbackCells are effectively const-after-init and so
        // they are marked as kNoWriteBarrier here (because the fields will not be
        // written to).
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"FeedbackCellDispatchHandle".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    /// Provides access to a FeedbackVector fields.
    pub unsafe fn ForFeedbackVectorInvocationCount() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FeedbackVector, invocation_count_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kInt32,
            MachineType::Int32(),
            kNoWriteBarrier,
            c"FeedbackVectorInvocationCount".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForFeedbackVectorFlags() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FeedbackVector, flags_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            (*TypeCache::Get()).kUint16,
            MachineType::Uint16(),
            kNoWriteBarrier,
            c"FeedbackVectorFlags".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForFeedbackVectorClosureFeedbackCellArray() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            offset_of!(FeedbackVector, closure_feedback_cell_array_) as i32,
            MaybeHandle::<Name>::new_T_39::<Name>(Handle::<Name>::new()),
            OptionalRef::<MapRef>::new(),
            Type::Any(),
            MachineType::TaggedPointer(),
            kFullWriteBarrier,
            c"FeedbackVectorClosureFeedbackCellArray".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *access
    }

    pub unsafe fn ForWasmArrayLength() -> FieldAccess {
        rt::local!(v_1, FieldAccess);
        FieldAccess::ctor(
            v_1,
            kTaggedBase,
            offset_of!(WasmArray, length_) as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"WasmArrayLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *v_1
    }

    pub unsafe fn ForWasmDispatchTableLength() -> FieldAccess {
        rt::local!(v_1, FieldAccess);
        FieldAccess::ctor(
            v_1,
            kTaggedBase,
            WasmDispatchTable::kLengthOffset as i32,
            MaybeHandle::<Name>::new(),
            OptionalRef::<MapRef>::new(),
            Type::OtherInternal(),
            MachineType::Uint32(),
            kNoWriteBarrier,
            c"WasmDispatchTableLength".as_ptr(),
            ConstFieldInfo::None_(),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        *v_1
    }
}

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
    pub unsafe fn ForJSTypedArrayByteLength() -> FieldAccess { Self::ForJSArrayBufferViewByteLength() }

    #[inline]
    pub unsafe fn ForJSDataViewByteLength() -> FieldAccess { Self::ForJSArrayBufferViewByteLength() }
}
