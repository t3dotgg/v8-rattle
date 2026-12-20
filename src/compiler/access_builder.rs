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
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray,
};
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
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashTable};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::Representation;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ConsString, ExternalString, SeqOneByteString, SeqTwoByteString, SlicedString, String_, ThinString,
};
use crate::src::sandbox::trusted_pointer_tag::{kRegExpDataTrustedPointerTag, kTrustedPointerNullTag};
use crate::src::wasm::wasm_objects::{WasmArray, WasmDispatchTable};
use rt::offset_of;

impl AccessBuilder {
    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForHeapNumberOrOddballValue() -> FieldAccess { Self::ForHeapNumberValue() }

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForFixedArrayLengthLegacy() -> FieldAccess {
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForWeakFixedArrayLength() -> FieldAccess {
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForArgumentsLength() -> FieldAccess {
        let offset = JSStrictArgumentsObject::kLengthOffset;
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

    // static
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

    // static
    pub unsafe fn ForFixedArraySlot(index: usize, write_barrier_kind: WriteBarrierKind) -> FieldAccess {
        let offset = TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(index as i32);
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForWeakFixedArraySlot(index: i32) -> FieldAccess {
        let offset = TaggedArrayBase_WeakFixedArray_MaybeObject::internal_OffsetOfElementAt_i32_91caf(index);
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // statics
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForHashTableBaseNumberOfElements() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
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

    // static
    pub unsafe fn ForHashTableBaseNumberOfDeletedElement() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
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

    // static
    pub unsafe fn ForHashTableBaseCapacity() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(HashTableBase::kCapacityIndex),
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
    pub unsafe fn ForDictionaryNextEnumerationIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(kNextEnumerationIndexIndex),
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

    // static
    pub unsafe fn ForDictionaryObjectHashIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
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

    // static
    pub unsafe fn ForNameDictionaryFlagsIndex() -> FieldAccess {
        rt::local!(access, FieldAccess);
        FieldAccess::ctor(
            access,
            kTaggedBase,
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(NameDictionary::kFlagsIndex),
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

    // static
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

// This access builder provides a set of static methods constructing commonly
// used FieldAccess and ElementAccess descriptors. These descriptors serve as
// parameters to simplified load/store operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessBuilder {
    pub _empty: u8,
}

impl AccessBuilder {
    // Provides access to JSTypedArray::byteLength() field.
    #[inline]
    pub unsafe fn ForJSTypedArrayByteLength() -> FieldAccess { Self::ForJSArrayBufferViewByteLength() }

    #[inline]
    pub unsafe fn ForJSDataViewByteLength() -> FieldAccess { Self::ForJSArrayBufferViewByteLength() }
}
