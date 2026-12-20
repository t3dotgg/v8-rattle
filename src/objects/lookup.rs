// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-inl.h, src/objects/lookup.cc, src/objects/lookup.h

use crate::instance_types;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::AllowJSObjectModification;
use crate::src::common::globals::{
    ShouldThrow, StoreOrigin, allocation_type, kAcquireLoad, kHoleNanInt64, kRelaxedLoad, kRelaxedStore, kReleaseStore,
    store_origin,
};
use crate::src::copies::base::logging::{CmpEQImpl_Tagged_Map_ref_d225, CmpEQImpl_Tagged_Object_ref_Tagged_Map_ref};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Union_JSObject_JSProxy, DirectHandle_Union_Map_PropertyCell,
    DirectHandle_Union_Smi_Cell, Handle, direct_handle_Object, direct_handle_T_LocalIsolate_ptr_145, handle_Smi,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::numbers::conversions::IsSpecialIndex;
use crate::src::objects::api_callbacks::{AccessCheckInfo, GetHolderForApi, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    TryCast_AccessorPair_Object_DirectHandle, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::{DescriptorArray, ENTRY, can_search, search};
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
    NumberDictionary,
};
use crate::src::objects::elements::ElementsAccessor_vtable;
use crate::src::objects::elements_kind::{
    ElementsKind, GetHoleyElementsKind, GetMoreGeneralElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS,
    HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS,
    IsDictionaryElementsKind, IsFrozenElementsKind, IsHoleyElementsKind, IsHoleyElementsKindForRead,
    IsNonextensibleElementsKind, IsSealedElementsKind, IsSmiOrObjectElementsKind, IsStringWrapperElementsKind,
    PACKED_DOUBLE_ELEMENTS, PACKED_FROZEN_ELEMENTS, PACKED_SEALED_ELEMENTS,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    BIT_FIELD_3, CAGE, DESCRIPTORS, DESCRIPTORS_MASK, DESCRIPTORS_SHIFT, ELEMENTS, ENTRIES, FIRST, HeapObject,
    IS_DICTIONARY_MAP, IsAccessorPair, IsFixedArray_Tagged_HeapObject, IsJSArrayConstructor, IsJSArrayIterator,
    IsJSArrayIteratorPrototype, IsJSArray_Tagged_HeapObject, IsJSFunction, IsJSGlobalObject_Tagged_HeapObject,
    IsJSGlobalProxy, IsJSIteratorPrototype, IsJSMapIteratorPrototype, IsJSMapIterator_Tagged_HeapObject, IsJSObject,
    IsJSObjectPrototype, IsJSObject_Tagged_HeapObject, IsJSPrimitiveWrapper_Tagged_HeapObject, IsJSPromiseConstructor,
    IsJSPromisePrototype, IsJSPromise_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject, IsJSReceiver,
    IsJSRegExpConstructor, IsJSRegExpPrototype, IsJSRegExp_Tagged_HeapObject, IsJSSetIteratorPrototype,
    IsJSSetIterator_Tagged_HeapObject, IsJSSetPrototype, IsJSSet_Tagged_HeapObject, IsJSStringIterator,
    IsJSStringIteratorPrototype, IsJSTypedArrayPrototype, IsJSTypedArray_Tagged_HeapObject, IsMap,
    IsNumberDictionary_Tagged_HeapObject, IsPropertyCell_Tagged_HeapObject, IsString, IsString_Tagged_HeapObject,
    IsSymbol_Tagged_HeapObject, IsTypedArrayConstructor, IsUninitializedHeapNumber, IsWasmObject_Tagged_HeapObject,
    KIND_SHIFT, LENGTH, PROPERTIES, PROTOTYPE, TAG, TYPE_AND_BITS, object_at, object_of, word,
};
use crate::src::objects::hole::{TheHole, UninitializedHole};
use crate::src::objects::instance_type::{
    IsAnyWasmObjectMap, IsInternalizedString_InstanceType, IsJSArrayMap, IsJSGlobalObjectMap, IsJSGlobalProxyMap,
    IsJSModuleNamespaceMap, IsJSProxyMap, IsMaybeReadOnlyJSObjectMap, IsThinString_InstanceType,
    kIsNotInternalizedMask, kIsNotStringMask, kNotInternalizedTag,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, IsSpecialReceiverMap, IsStringWrapper_Tagged_HeapObject, KEEP_INOBJECT_PROPERTIES,
    Object, PropertyNormalizationMode, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsNull_Tagged_HeapObject, IsPropertyCellHole, IsUninitializedHole};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    DONT_ENUM, FROZEN, PropertyAttributes, PropertyConstness, PropertyDetails, READ_ONLY, Representation, SEALED,
    property_cell_type, property_constness, property_kind, property_location,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged_803d, Tagged_Object, Tagged_Union_Smi_Hole, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, Union_e133, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::unicode::Latin1;
use rt::offset_of;

impl LookupIterator {
    // Include the non-inl header before the rest of the headers.

    // Include other inline headers *after* including lookup.h, such that e.g. the
    // definition of LookupIterator is available (and this comment prevents
    // clang-format from merging that include into the following ones).

    /// {name} is guaranteed to be a property name (and not e.g. "123").
    /// TODO(leszeks): Port these constructors to use JSAny.
    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            name,
            Self::kInvalidIndex,
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
        lookup_start_object: DirectHandle<JSAny>,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            name,
            Self::kInvalidIndex,
            lookup_start_object,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        index: usize,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            DirectHandle::<Name>::new(),
            Self::AssumeValidIndex(this, index),
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn ctor_DirectHandle_JSAny(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        index: usize,
        lookup_start_object: DirectHandle<JSAny>,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            DirectHandle::<Name>::new(),
            Self::AssumeValidIndex(this, index),
            lookup_start_object,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        key: PropertyKey,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            key.name(),
            key.index(),
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        key: PropertyKey,
        lookup_start_object: DirectHandle<JSAny>,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            key.name(),
            key.index(),
            lookup_start_object,
            configuration,
        );
    }

    // This private constructor is the central bottleneck that all the other
    // constructors use.
    #[inline(always)]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
        index: usize,
        lookup_start_object: DirectHandle<JSAny>,
        configuration: LookupIterator_Configuration,
    ) {
        if index == Self::kInvalidIndex {
            with_name(this, isolate, receiver, name, lookup_start_object, configuration);
        } else if index <= JSObject::kMaxElementIndex as usize {
            with_index(this, isolate, receiver, name, index, lookup_start_object, configuration);
        } else {
            with_large_index(this, isolate, receiver, name, index, lookup_start_object, configuration);
        }
    }
}

impl PropertyKey {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, index: f64) -> Self {
        Self { name_: DirectHandle::<Name>::new(), index_: rt::f64_to_usize(index) }
    }

    /// Shortcut for constructing PropertyKey from an active LookupIterator.
    #[inline]
    pub unsafe fn new_DirectHandle(isolate: *mut Isolate, name: DirectHandle<Name>, index: usize) -> Self {
        Self { name_: name, index_: index }
    }

    /// {name} might be a string representation of an element index.
    #[inline]
    pub unsafe fn ctor_DirectHandle(this: *mut Self, isolate: *mut Isolate, name: DirectHandle<Name>) {
        (*this).name_ = DirectHandle::<Name>::new();
        if Name::AsIntegerIndex(name.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut (*this).index_) {
            (*this).name_ = name;
        } else {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), name);
        }
    }

    #[inline]
    pub unsafe fn ctor_Handle(this: *mut Self, isolate: *mut Isolate, name: Handle<Name>) {
        (*this).name_ = DirectHandle::<Name>::new();
        if Name::AsIntegerIndex(name.internal_op_arrow_const_e867b().op_arrow(), &raw mut (*this).index_) {
            (*this).name_ = DirectHandle::<Name>::internal_new_T_674_f08ef(name);
        } else {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = DirectHandle::<Name>::internal_new_T_674_f08ef(Factory::InternalizeName_Name(
                Isolate::factory(isolate),
                name,
            ));
        }
    }

    /// {valid_key} is a Name or Number.
    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_T_171_d0afd<T: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        valid_key: DirectHandle<T>,
    ) {
        (*this).name_ = DirectHandle::<Name>::new();
        let mut valid_obj =
            internal_Cast_T_SourceLocation_520_cef79::<T, Object>(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.internal_op_deref_const_1a7e3(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.internal_op_deref_const_1a7e3()) {
            // Negative or out of range -> treat as named property.
            valid_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
                FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    valid_obj,
                    number_cache_mode::kBoth,
                ),
            );
        }
        (*this).name_ =
            internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(valid_obj, SourceLocation::CurrentIfDebug());
        if !Name::AsIntegerIndex(
            (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut (*this).index_,
        ) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_T_171_6ae89<T: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        valid_key: Handle<T>,
    ) {
        (*this).name_ = DirectHandle::<Name>::new();
        let mut valid_obj =
            internal_Cast_T_SourceLocation_520_d4b93::<T, Object>(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.internal_op_deref_const_2e33d(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.internal_op_deref_const_2e33d()) {
            // Negative or out of range -> treat as named property.
            valid_obj = Handle::<Object>::new_T_172::<String_>(
                FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(valid_obj),
                    number_cache_mode::kBoth,
                ),
            );
        }
        (*this).name_ =
            DirectHandle::<Name>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Object, Name>(
                valid_obj,
                SourceLocation::CurrentIfDebug(),
            ));
        if !Name::AsIntegerIndex(
            (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut (*this).index_,
        ) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }

    /// {key} could be anything.
    pub unsafe fn ctor_Object_DirectHandle(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Object>,
        success: *mut bool,
    ) {
        (*this).name_ = DirectHandle::<Name>::new();
        if Object::ToIntegerIndex(key.internal_op_deref_const_1a7e3(), &raw mut (*this).index_) {
            *success = true;
            return;
        }
        *success =
            Object::ToName_DirectHandle(isolate, key).internal_ToHandle_T_const_282_87837(&raw mut (*this).name_);
        if !*success {
            (*this).index_ = LookupIterator::kInvalidIndex;
            return;
        }
        if !Name::AsIntegerIndex(
            (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut (*this).index_,
        ) {
            // Make sure the name is internalized.
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
            // {AsIntegerIndex} may modify {index_} before deciding to fail.
            (*this).index_ = LookupIterator::kInvalidIndex;
        }
    }

    pub unsafe fn ctor_Object_Handle(this: *mut Self, isolate: *mut Isolate, key: Handle<Object>, success: *mut bool) {
        (*this).name_ = DirectHandle::<Name>::new();
        if Object::ToIntegerIndex(key.internal_op_deref_const_2e33d(), &raw mut (*this).index_) {
            *success = true;
            return;
        }
        *success = Object::ToName_Handle(isolate, key).internal_ToHandle_T_const_35_257d1(&raw mut (*this).name_);
        if !*success {
            (*this).index_ = LookupIterator::kInvalidIndex;
            return;
        }
        if !Name::AsIntegerIndex(
            (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut (*this).index_,
        ) {
            // Make sure the name is internalized.
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
            // {AsIntegerIndex} may modify {index_} before deciding to fail.
            (*this).index_ = LookupIterator::kInvalidIndex;
        }
    }

    #[inline]
    pub unsafe fn is_element(self) -> bool { self.index_ != LookupIterator::kInvalidIndex }

    #[inline]
    pub unsafe fn GetName(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<Name> {
        if (*this).name_.is_null() {
            (*this).name_ = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::SizeToString(
                Isolate::factory(isolate),
                (*this).index_,
                true,
            ));
        }
        (*this).name_
    }
}

impl LookupIterator {
    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle<Name> { (*this).name_ }

    /// Same as name() but with relaxed DCHECKs for transition case.
    #[inline]
    pub unsafe fn name_for_transition(this: *const Self) -> DirectHandle<Name> { (*this).name_ }

    #[inline]
    pub unsafe fn GetName(this: *mut Self) -> DirectHandle<Name> {
        if (*this).name_.is_null() {
            (*this).name_ = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::SizeToString(
                Self::factory(this),
                (*this).index_,
                true,
            ));
        }
        (*this).name_
    }

    /// Helper method for creating a copy of of the iterator.
    #[inline]
    pub unsafe fn GetKey(this: *const Self) -> PropertyKey {
        PropertyKey::new_DirectHandle((*this).isolate_, (*this).name_, (*this).index_)
    }

    /// Returns true if this LookupIterator has an index that counts as an
    /// element for the given object (up to kMaxArrayIndex for JSArrays,
    /// any integer for JSTypedArrays).
    #[inline]
    pub unsafe fn IsElement_Tagged_JSReceiver(this: *const Self, object: internal_Tagged_c3d49<JSReceiver>) -> bool {
        (*this).index_ <= JSObject::kMaxElementIndex as usize
            || ((*this).index_ != Self::kInvalidIndex
                && Map::has_any_typed_array_or_wasm_array_elements(
                    HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow(),
                ))
    }

    #[inline]
    pub unsafe fn IsAnyPrivateName(this: *const Self) -> bool {
        !Self::IsElement(this)
            && Name::IsAnyPrivateName(Self::name(this).op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn is_dictionary_holder(this: *const Self) -> bool {
        !JSReceiver::HasFastProperties((*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn transition_map(this: *const Self) -> DirectHandle<Map> {
        internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<Map, PropertyCell>, Map>(
            (*this).transition_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn transition_cell(this: *const Self) -> DirectHandle<PropertyCell> {
        internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<Map, PropertyCell>, PropertyCell>(
            (*this).transition_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetHolder<T: Copy>(this: *const Self) -> DirectHandle<T> {
        // Holder is not initialized in this state and one should use
        // lookup_start_object() instead.
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, T>((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetStoreTarget<T: Copy>(this: *const Self) -> DirectHandle<T> {
        if IsJSGlobalProxy((*this).receiver_.internal_op_deref_const_8c205().base) {
            let prototype = Map::prototype(
                HeapObject::map(
                    internal_Cast_T_SourceLocation_520_7b03b::<JSAny, JSGlobalProxy>(
                        (*this).receiver_.internal_op_deref_const_8c205(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const HeapObject,
                )
                .op_arrow(),
            )
            .base;
            if IsJSGlobalObject_Tagged_HeapObject(prototype) {
                return DirectHandle::<T>::new_T_669::<JSGlobalObject>(
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSGlobalObject>(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSGlobalObject>(
                            prototype,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    ),
                );
            }
        }
        internal_Cast_T_SourceLocation_520_cef79::<JSAny, T>((*this).receiver_, SourceLocation::CurrentIfDebug())
    }

    /// PROPERTY
    #[inline]
    pub unsafe fn ExtendingNonExtensible(this: *mut Self, receiver: DirectHandle<JSReceiver>) -> bool {
        let receiver_map =
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        if Map::is_extensible(receiver_map.op_arrow()) {
            return false;
        }
        // Extending with elements and non-private properties is not allowed.
        if Self::IsElement(this)
            || !Name::IsAnyPrivate((*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            return true;
        }
        // These JSObject types are wrappers around a set of primitive values
        // and exist only for the purpose of passing the data across V8 Api.
        // They are not supposed to be ever leaked to user JS code.
        rt::check!(!IsMaybeReadOnlyJSObjectMap(receiver_map), V8_Fatal, c"!IsMaybeReadOnlyJSObjectMap(receiver_map)");
        // Wasm objects have a fixed layout and must never transition their map.
        if IsAnyWasmObjectMap(receiver_map) {
            return true;
        }
        // Extending non-extensible objects with private fields is currently allowed,
        // but we're disallowing it soon.
        // Internal private symbols are engine implementation details and can always
        // be added to non-extensible objects.
        if Name::IsPrivateInternal((*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        Isolate::CountUsage(
            Self::isolate(this),
            crate::include::v8_isolate::Isolate::kExtendingNonExtensibleWithPrivate,
        );
        (*v8_flags.p()).js_nonextensible_applies_to_private.to_bool()
    }

    #[inline]
    pub unsafe fn IsCacheableTransition(this: *mut Self) -> bool {
        if IsPropertyCell_Tagged_HeapObject((*this).transition_.internal_op_deref_const_5a375().base)
            || (Map::is_dictionary_map(
                Self::transition_map(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) && !JSReceiver::HasFastProperties(
                Self::GetStoreTarget::<JSReceiver>(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
        {
            return true;
        }
        let back_pointer = Tagged_Object::new_TaggedImpl_1_usize(
            Map::GetBackPointer(Self::transition_map(this).op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        );
        if IsMap(back_pointer) {
            let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Map_ref(
                back_pointer,
                HeapObject::map(
                    Self::GetStoreTarget::<JSReceiver>(this).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const HeapObject,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"back_pointer == GetStoreTarget<JSReceiver>()->map()");
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn UpdateProtector_Isolate_ptr(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
        value: MaybeDirectHandle<Object>,
        old_value: MaybeDirectHandle<Object>,
    ) {
        // This check must be kept in sync with
        // CodeStubAssembler::CheckForAssociatedProtector!
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let maybe_protector = roots.IsNameForProtector(name.internal_op_deref_const_6bcd5().base);
        if maybe_protector {
            Self::InternalUpdateProtector(isolate, receiver, name, value, old_value);
        }
    }

    #[inline]
    pub unsafe fn UpdateProtector(
        this: *mut Self,
        value: MaybeDirectHandle<Object>,
        old_value: MaybeDirectHandle<Object>,
    ) {
        if Self::IsElement(this) {
            return;
        }
        Self::UpdateProtector_Isolate_ptr((*this).isolate_, (*this).receiver_, (*this).name_, value, old_value);
    }

    #[inline]
    pub unsafe fn descriptor_number(this: *const Self) -> InternalIndex { (*this).number_ }

    #[inline]
    pub unsafe fn dictionary_entry(this: *const Self) -> InternalIndex { (*this).number_ }

    #[inline]
    pub unsafe fn GetInterceptor_0(
        this: *const Self,
        holder: internal_Tagged_c3d49<JSObject>,
    ) -> internal_Tagged_c3d49<InterceptorInfo> {
        JSObject::GetNamedInterceptor(holder.op_arrow())
    }

    #[inline]
    pub unsafe fn GetInterceptor_1(
        this: *const Self,
        holder: internal_Tagged_c3d49<JSObject>,
    ) -> internal_Tagged_c3d49<InterceptorInfo> {
        if (*this).index_ <= JSObject::kMaxElementIndex as usize {
            JSObject::GetIndexedInterceptor(holder.op_arrow())
        } else {
            JSObject::GetNamedInterceptor(holder.op_arrow())
        }
    }

    #[inline]
    pub unsafe fn GetInterceptor(this: *const Self) -> DirectHandle<InterceptorInfo> {
        let holder = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            (*this).holder_.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        let result: internal_Tagged_c3d49<InterceptorInfo> = if Self::IsElement_Tagged_JSReceiver(
            this,
            <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_2b277::<JSObject>(holder),
        ) {
            Self::GetInterceptor_1(this, holder)
        } else {
            Self::GetInterceptor_0(this, holder)
        };
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InterceptorInfo>(result, (*this).isolate_)
    }
}

impl Object {
    #[inline]
    pub unsafe fn GetProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Self> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it,
            isolate,
            object,
            name,
            LookupIterator::DEFAULT,
        );
        if !LookupIterator::IsFound(it) {
            return MaybeHandle::<Self>::new_T_39::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        Self::GetProperty(it, false)
    }

    #[inline]
    pub unsafe fn GetElement(isolate: *mut Isolate, object: DirectHandle<JSAny>, index: u32) -> MaybeHandle<Self> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor(it, isolate, object, index as usize, LookupIterator::DEFAULT);
        if !LookupIterator::IsFound(it) {
            return MaybeHandle::<Self>::new_T_39::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                LookupIterator::factory(it) as *mut FactoryBase<Factory>,
            ));
        }
        Self::GetProperty(it, false)
    }

    #[inline]
    pub unsafe fn SetElement(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        index: u32,
        value: DirectHandle<Self>,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(it, LookupIterator);
        LookupIterator::ctor(it, isolate, object, index as usize, LookupIterator::DEFAULT);
        if Self::SetProperty(it, value, store_origin::kMaybeKeyed, v8_Just_T_140_d378b::<ShouldThrow>(should_throw))
            .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(value)
    }

    #[inline]
    pub unsafe fn GetPropertyOrElement_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Self> {
        Self::GetPropertyOrElement(isolate, object, {
            rt::local!(v_1, PropertyKey);
            PropertyKey::ctor_DirectHandle(v_1, isolate, name);
            *v_1
        })
    }

    #[inline]
    pub unsafe fn GetPropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        key: PropertyKey,
    ) -> MaybeHandle<Self> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            object,
            key,
            LookupIterator::DEFAULT,
        );
        Self::GetProperty(it, false)
    }

    #[inline]
    pub unsafe fn SetPropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        key: PropertyKey,
        value: DirectHandle<Self>,
        should_throw: Maybe<u32>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            object,
            key,
            LookupIterator::DEFAULT,
        );
        if Self::SetProperty(it, value, store_origin, should_throw).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(value)
    }
}

impl LookupIterator {
    pub unsafe fn Start_0(this: *mut Self) {
        if IsJSReceiver((*this).lookup_start_object_.internal_op_deref_const_8c205().base) {
            (*this).holder_ = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                (*this).lookup_start_object_,
                SourceLocation::CurrentIfDebug(),
            );
        } else {
            // Strings are the only non-JSReceiver objects with properties (only
            // elements and 'length') directly on the wrapper. Inline the lookup
            // implementation here.
            if IsString((*this).lookup_start_object_.internal_op_deref_const_8c205().base)
                && (*this)
                    .name_
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base
                    .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).length_string().base.base.base)
            {
                (*this).has_property_ = true;
                (*this).state_ = Self::STRING_LOOKUP_START_OBJECT;
                return;
            }
            if !Self::check_prototype_chain(this) {
                // This is an attempt to perform an own property lookup on a
                // non-JSReceiver that doesn't have any properties.
                (*this).has_property_ = false;
                (*this).state_ = Self::NOT_FOUND;
                return;
            }
            (*this).holder_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(
                Self::GetRootForNonJSReceiver(this),
                (*this).isolate_,
            );
        }
        // This is a regular JSReceiver lookup.
        (*this).has_property_ = false;
        (*this).state_ = Self::NOT_FOUND;
        let holder = (*this).holder_.internal_op_deref_const_6bcd5();
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        (*this).state_ = Self::LookupInHolder_0(this, map, holder);
        if Self::IsFound(this) {
            return;
        }
        Self::NextInternal_0(this, map, holder);
    }

    pub unsafe fn Start_1(this: *mut Self) {
        if IsJSReceiver((*this).lookup_start_object_.internal_op_deref_const_8c205().base) {
            (*this).holder_ = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(
                (*this).lookup_start_object_,
                SourceLocation::CurrentIfDebug(),
            );
        } else {
            // Strings are the only non-JSReceiver objects with properties (only
            // elements and 'length') directly on the wrapper. Inline the lookup
            // implementation here.
            if IsString((*this).lookup_start_object_.internal_op_deref_const_8c205().base)
                && (*this).index_
                    < String_::length(
                        internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(
                            (*this).lookup_start_object_.internal_op_deref_const_8c205(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ) as usize
            {
                (*this).has_property_ = true;
                (*this).state_ = Self::STRING_LOOKUP_START_OBJECT;
                return;
            }
            if !Self::check_prototype_chain(this) {
                // This is an attempt to perform an own property lookup on a
                // non-JSReceiver that doesn't have any properties.
                (*this).has_property_ = false;
                (*this).state_ = Self::NOT_FOUND;
                return;
            }
            (*this).holder_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(
                Self::GetRootForNonJSReceiver(this),
                (*this).isolate_,
            );
        }
        // This is a regular JSReceiver lookup.
        (*this).has_property_ = false;
        (*this).state_ = Self::NOT_FOUND;
        let holder = (*this).holder_.internal_op_deref_const_6bcd5();
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        (*this).state_ = Self::LookupInHolder_1(this, map, holder);
        if Self::IsFound(this) {
            return;
        }
        Self::NextInternal_1(this, map, holder);
    }

    pub unsafe fn Next(this: *mut Self) {
        (*this).has_property_ = false;
        let holder = (*this).holder_.internal_op_deref_const_6bcd5();
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        if IsSpecialReceiverMap(map) {
            (*this).state_ = if Self::IsElement(this) {
                Self::LookupInSpecialHolder_1(this, map, holder)
            } else {
                Self::LookupInSpecialHolder_0(this, map, holder)
            };
            if Self::IsFound(this) {
                return;
            }
        } else {
            (*this).state_ = Self::NOT_FOUND;
        }
        if Self::IsElement(this) {
            Self::NextInternal_1(this, map, holder);
        } else {
            Self::NextInternal_0(this, map, holder);
        }
    }

    pub unsafe fn NextInternal_0(
        this: *mut Self,
        orig_map: internal_Tagged_c3d49<Map>,
        mut holder: internal_Tagged_c3d49<JSReceiver>,
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(Self::NOT_FOUND, (*this).state_);
        rt::check!(_cmp, V8_Fatal, c"NOT_FOUND == state_");
        let mut map = orig_map;
        loop {
            'next: {
                let maybe_holder = Self::NextHolder(this, map);
                if maybe_holder.base.is_null() {
                    let on_1 = (*this).interceptor_state_;
                    match on_1 {
                        // We're at the end of the chain, and haven't found anything, so
                        // non-masking interceptors can be applied.
                        lookup_iterator_interceptor_state::kSkipNonMasking
                        | lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty => {
                            if on_1 == lookup_iterator_interceptor_state::kSkipNonMasking {
                                // If we've found a non-masking interceptor, but we're not checking
                                // the prototype chain, we need to do this now.
                                if !Self::check_prototype_chain(this) {
                                    (*this).interceptor_state_ =
                                        lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty;
                                    break 'next;
                                }
                            }
                            Self::RestartLookupForNonMaskingInterceptors_0(this);
                            return;
                        }
                        _ => {}
                    }
                    (*this).state_ = Self::NOT_FOUND;
                    if holder.base.base.op_ne::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base) {
                        (*this).holder_ =
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(holder, (*this).isolate_);
                    }
                    return;
                }
                holder = maybe_holder;
                map = HeapObject::map(holder.op_arrow() as *const HeapObject);
                (*this).state_ = Self::LookupInHolder_0(this, map, holder);
                if (*this).interceptor_state_ == lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty
                    && Self::IsFound(this)
                {
                    // In theory we also need to check JSPROXY but since the iterator doesn't
                    // know which question to ask, we assume the lookup succeeds.
                    match (*this).state_ {
                        // https://webidl.spec.whatwg.org/#dfn-named-property-visibility says a
                        // second named interceptor on the prototype chain is invisible. This
                        // only applies to named interceptors, not indexed ones.
                        Self::INTERCEPTOR => break 'next,
                        Self::ACCESS_CHECK => {
                            // If an access check fails, we assume the lookup succeeds.
                            if Self::HasAccess(this) {
                                break 'next;
                            }
                        }
                        _ => {}
                    }
                    // We need fully reset state, since this is not a true hit.
                    (*this).number_ = InternalIndex::NotFound();
                    (*this).property_details_ = PropertyDetails::Empty(property_cell_type::kNoCell);
                    (*this).state_ = Self::NOT_FOUND;
                    if holder.base.base.op_ne::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base) {
                        (*this).holder_ =
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(holder, (*this).isolate_);
                    }
                    return;
                }
            }
            if Self::IsFound(this) {
                break;
            }
        }
        (*this).holder_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(holder, (*this).isolate_);
    }

    pub unsafe fn NextInternal_1(
        this: *mut Self,
        orig_map: internal_Tagged_c3d49<Map>,
        mut holder: internal_Tagged_c3d49<JSReceiver>,
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(Self::NOT_FOUND, (*this).state_);
        rt::check!(_cmp, V8_Fatal, c"NOT_FOUND == state_");
        let mut map = orig_map;
        loop {
            'next: {
                let maybe_holder = Self::NextHolder(this, map);
                if maybe_holder.base.is_null() {
                    let on_1 = (*this).interceptor_state_;
                    match on_1 {
                        // We're at the end of the chain, and haven't found anything, so
                        // non-masking interceptors can be applied.
                        lookup_iterator_interceptor_state::kSkipNonMasking
                        | lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty => {
                            if on_1 == lookup_iterator_interceptor_state::kSkipNonMasking {
                                // If we've found a non-masking interceptor, but we're not checking
                                // the prototype chain, we need to do this now.
                                if !Self::check_prototype_chain(this) {
                                    (*this).interceptor_state_ =
                                        lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty;
                                    break 'next;
                                }
                            }
                            Self::RestartLookupForNonMaskingInterceptors_1(this);
                            return;
                        }
                        _ => {}
                    }
                    (*this).state_ = Self::NOT_FOUND;
                    if holder.base.base.op_ne::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base) {
                        (*this).holder_ =
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(holder, (*this).isolate_);
                    }
                    return;
                }
                holder = maybe_holder;
                map = HeapObject::map(holder.op_arrow() as *const HeapObject);
                (*this).state_ = Self::LookupInHolder_1(this, map, holder);
                if (*this).interceptor_state_ == lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty
                    && Self::IsFound(this)
                {
                    // In theory we also need to check JSPROXY but since the iterator doesn't
                    // know which question to ask, we assume the lookup succeeds.
                    match (*this).state_ {
                        // https://webidl.spec.whatwg.org/#dfn-named-property-visibility says a
                        // second named interceptor on the prototype chain is invisible. This
                        // only applies to named interceptors, not indexed ones.
                        Self::INTERCEPTOR => {}
                        Self::ACCESS_CHECK => {
                            // If an access check fails, we assume the lookup succeeds.
                            if Self::HasAccess(this) {
                                break 'next;
                            }
                        }
                        _ => {}
                    }
                    // We need fully reset state, since this is not a true hit.
                    (*this).number_ = InternalIndex::NotFound();
                    (*this).property_details_ = PropertyDetails::Empty(property_cell_type::kNoCell);
                    (*this).state_ = Self::NOT_FOUND;
                    if holder.base.base.op_ne::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base) {
                        (*this).holder_ =
                            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(holder, (*this).isolate_);
                    }
                    return;
                }
            }
            if Self::IsFound(this) {
                break;
            }
        }
        if IsJSArrayMap(orig_map) {
            Isolate::CountUsage((*this).isolate_, crate::include::v8_isolate::Isolate::kHoleyArrayReadthrough);
        }
        (*this).holder_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(holder, (*this).isolate_);
    }

    pub unsafe fn RestartInternal_0(this: *mut Self, interceptor_state: LookupIterator_InterceptorState) {
        (*this).interceptor_state_ = interceptor_state;
        if false {
            look_up_index(this, (*this).index_);
        } else {
            look_up_name(this, object_of((*this).name_));
        }
    }

    pub unsafe fn RestartInternal_1(this: *mut Self, interceptor_state: LookupIterator_InterceptorState) {
        (*this).interceptor_state_ = interceptor_state;
        if true {
            look_up_index(this, (*this).index_);
        } else {
            look_up_name(this, object_of((*this).name_));
        }
    }

    /// Checks index validity in a TypedArray again, but doesn't do the whole
    /// lookup anew (holder doesn't change).
    pub unsafe fn RecheckTypedArrayBounds(this: *mut Self) {
        if !Self::IsElement_Tagged_JSReceiver(this, (*this).holder_.internal_op_deref_const_6bcd5()) {
            // This happens when the index is not an allowed index.
            return;
        }
        let js_object = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            (*this).holder_.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        );
        let accessor = JSObject::GetElementsAccessor(js_object.op_arrow());
        let backing_store = JSObject::elements(js_object.op_arrow());
        (*this).number_ = ((**(accessor as *const *const ElementsAccessor_vtable)).GetEntryForIndex)(
            accessor,
            (*this).isolate_,
            rt::same_bytes(js_object),
            rt::same_bytes(backing_store),
            (*this).index_,
        );
        if (*this).number_.is_not_found() {
            // The state is already TYPED_ARRAY_INDEX_NOT_FOUND.
            return;
        }
        (*this).property_details_ = ((**(accessor as *const *const ElementsAccessor_vtable)).GetDetails)(
            accessor,
            rt::same_bytes(js_object),
            rt::same_bytes((*this).number_),
        );
        (*this).has_property_ = true;
        (*this).state_ = Self::DATA;
    }

    pub unsafe fn GetRootForNonJSReceiver(this: *const Self) -> internal_Tagged_c3d49<JSReceiver> {
        // Own property lookup case is handled before calling this method.
        let root = Map::prototype(
            Object::GetPrototypeChainRootMap(
                (*this).lookup_start_object_.internal_op_deref_const_8c205().base,
                (*this).isolate_,
            )
            .op_arrow(),
        )
        .base;
        if IsNull_Tagged_HeapObject(root) {
            Isolate::PushStackTraceAndDie(
                (*this).isolate_,
                c"null prototype chain root".as_ptr(),
                (*this).lookup_start_object_.internal_op_deref_const_8c205().base.base.ptr() as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSReceiver>(root, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn GetReceiverMap(this: *const Self) -> DirectHandle<Map> {
        if IsNumber((*this).receiver_.internal_op_deref_const_8c205().base) {
            return DirectHandle::<Map>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_heap_number_map_285fb(Self::factory(this) as *mut FactoryBase<Factory>),
            );
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            HeapObject::map(
                internal_Cast_T_SourceLocation_520_cef79::<JSAny, HeapObject>(
                    (*this).receiver_,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_3ce6b()
                .op_arrow(),
            ),
            (*this).isolate_,
        )
    }

    /// ACCESS_CHECK
    pub unsafe fn HasAccess(this: *const Self) -> bool {
        // TRANSITION is true when being called from DefineNamedOwnIC.
        Isolate::MayAccess(
            (*this).isolate_,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_)),
            Self::GetHolder::<JSObject>(this),
        )
    }

    pub unsafe fn ReloadPropertyInformation_0(this: *mut Self) {
        (*this).state_ = Self::BEFORE_PROPERTY;
        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kUninitialized;
        (*this).state_ = Self::LookupInHolder_0(
            this,
            HeapObject::map((*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).holder_.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn ReloadPropertyInformation_1(this: *mut Self) {
        (*this).state_ = Self::BEFORE_PROPERTY;
        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kUninitialized;
        (*this).state_ = Self::LookupInHolder_1(
            this,
            HeapObject::map((*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).holder_.internal_op_deref_const_6bcd5(),
        );
    }

    pub unsafe fn InternalUpdateProtector(
        isolate: *mut Isolate,
        receiver_generic: DirectHandle<JSAny>,
        name: DirectHandle<Name>,
        value: MaybeDirectHandle<Object>,
        old_value: MaybeDirectHandle<Object>,
    ) {
        if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
            return;
        }
        if !IsJSObject(receiver_generic.internal_op_deref_const_8c205().base) {
            return;
        }
        let receiver = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSObject>(
            receiver_generic,
            SourceLocation::CurrentIfDebug(),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.constructor_string().base.base.base) {
            // Setting the constructor property could change an instance's @@species
            if IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArrayInstanceConstructorModified);
                Protectors::InvalidateArraySpeciesLookupChain(isolate);
                return;
            } else if IsJSPromise_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsPromiseSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidatePromiseSpeciesLookupChain(isolate);
                return;
            } else if IsJSRegExp_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateRegExpSpeciesLookupChain(isolate);
                return;
            } else if IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsTypedArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateTypedArraySpeciesLookupChain(isolate);
                return;
            }
            if Map::is_prototype_map(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ) {
                // Setting the constructor of any prototype with the @@species protector
                // (of any realm) also needs to invalidate the protector.
                if Isolate::IsInCreationContext(
                    isolate,
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(
                        receiver.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    Context::INITIAL_ARRAY_PROTOTYPE_INDEX,
                ) {
                    if !Protectors::IsArraySpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Isolate::CountUsage(
                        isolate,
                        crate::include::v8_isolate::Isolate::kArrayPrototypeConstructorModified,
                    );
                    Protectors::InvalidateArraySpeciesLookupChain(isolate);
                } else if IsJSPromisePrototype(receiver.internal_op_deref_const_6bcd5().base) {
                    if !Protectors::IsPromiseSpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Protectors::InvalidatePromiseSpeciesLookupChain(isolate);
                } else if IsJSRegExpPrototype(receiver.internal_op_deref_const_6bcd5().base) {
                    if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Protectors::InvalidateRegExpSpeciesLookupChain(isolate);
                } else if IsJSTypedArrayPrototype(receiver.internal_op_deref_const_6bcd5().base) {
                    if !Protectors::IsTypedArraySpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Protectors::InvalidateTypedArraySpeciesLookupChain(isolate);
                }
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.next_string().base.base.base) {
            if IsJSArrayIterator(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSArrayIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                // Setting the next property of %ArrayIteratorPrototype% also needs to
                // invalidate the array iterator protector.
                if !Protectors::IsArrayIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateArrayIteratorLookupChain(isolate);
            } else if IsJSMapIterator_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSMapIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                if !Protectors::IsMapIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateMapIteratorLookupChain(isolate);
            } else if IsJSSetIterator_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSSetIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                if !Protectors::IsSetIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateSetIteratorLookupChain(isolate);
            } else if IsJSStringIterator(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSStringIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                // Setting the next property of %StringIteratorPrototype% invalidates the
                // string iterator protector.
                if !Protectors::IsStringIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateStringIteratorLookupChain(isolate);
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.species_symbol().base.base.base) {
            // Setting the Symbol.species property of any Array, Promise or TypedArray
            // constructor invalidates the @@species protector
            if IsJSArrayConstructor(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArraySpeciesModified);
                Protectors::InvalidateArraySpeciesLookupChain(isolate);
            } else if IsJSPromiseConstructor(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsPromiseSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidatePromiseSpeciesLookupChain(isolate);
            } else if IsJSRegExpConstructor(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateRegExpSpeciesLookupChain(isolate);
            } else if IsTypedArrayConstructor(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsTypedArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateTypedArraySpeciesLookupChain(isolate);
            }
        } else if name
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_eq::<1>(roots.is_concat_spreadable_symbol().base.base.base)
        {
            if !Protectors::IsIsConcatSpreadableLookupChainIntact(isolate) {
                return;
            }
            Protectors::InvalidateIsConcatSpreadableLookupChain(isolate);
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.iterator_symbol().base.base.base) {
            if IsJSArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
                if !Protectors::IsArrayIteratorLookupChainIntact(isolate) {
                    return;
                }
                // When the value of ArrayIterator is canonical, its behavior remains
                // unchanged.
                // Attributes:
                // 1. `writable` and `configurable` are trivial.
                // 2. `enumerable`: The default JSArray iterator only iterates over array
                // elements in the range [0..length). Making ArrayIterator enumerable does
                // not affect this behavior.
                // See: https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
                let mut the_old_value = DirectHandle::<Object>::new();
                let mut the_value = DirectHandle::<Object>::new();
                if old_value.internal_To_T_const_289_0bbc7(&raw mut the_old_value)
                    && value.internal_To_T_const_289_0bbc7(&raw mut the_value)
                    && the_old_value.is_identical_to_711::<Object>(the_value)
                {
                    return;
                }
                Protectors::InvalidateArrayIteratorLookupChain(isolate);
            } else if IsJSSet_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSSetIterator_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSSetIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSSetPrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                if Protectors::IsSetIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateSetIteratorLookupChain(isolate);
                }
            } else if IsJSMapIterator_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSMapIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                if Protectors::IsMapIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateMapIteratorLookupChain(isolate);
                }
            } else if IsJSIteratorPrototype(receiver.internal_op_deref_const_6bcd5().base) {
                if Protectors::IsMapIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateMapIteratorLookupChain(isolate);
                }
                if Protectors::IsSetIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateSetIteratorLookupChain(isolate);
                }
            } else if Isolate::IsInCreationContext(
                isolate,
                receiver.internal_op_deref_const_6bcd5(),
                Context::INITIAL_STRING_PROTOTYPE_INDEX,
            ) {
                // Setting the Symbol.iterator property of String.prototype invalidates
                // the string iterator protector. Symbol.iterator can also be set on a
                // String wrapper, but not on a primitive string. We only support
                // protector for primitive strings.
                if !Protectors::IsStringIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateStringIteratorLookupChain(isolate);
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.resolve_string().base.base.base) {
            if !Protectors::IsPromiseResolveLookupChainIntact(isolate) {
                return;
            }
            // Setting the "resolve" property on any %Promise% intrinsic object
            // invalidates the Promise.resolve protector.
            if IsJSPromiseConstructor(receiver.internal_op_deref_const_6bcd5().base) {
                Protectors::InvalidatePromiseResolveLookupChain(isolate);
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.then_string().base.base.base) {
            if !Protectors::IsPromiseThenLookupChainIntact(isolate) {
                return;
            }
            // Setting the "then" property on any JSPromise instance or on the
            // initial %PromisePrototype% invalidates the Promise#then protector.
            // Also setting the "then" property on the initial %ObjectPrototype%
            // invalidates the Promise#then protector, since we use this protector
            // to guard the fast-path in AsyncGeneratorResolve, where we can skip
            // the ResolvePromise step and go directly to FulfillPromise if we
            // know that the Object.prototype doesn't contain a "then" method.
            if IsJSPromise_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSObjectPrototype(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSPromisePrototype(receiver.internal_op_deref_const_6bcd5().base)
            {
                Protectors::InvalidatePromiseThenLookupChain(isolate);
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.match_all_symbol().base.base.base)
            || name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.replace_symbol().base.base.base)
            || name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.split_symbol().base.base.base)
        {
            if !Protectors::IsNumberStringNotRegexpLikeIntact(isolate) {
                return;
            }
            // We need to protect the prototype chains of `Number.prototype` and
            // `String.prototype`: that `Symbol.{matchAll|replace|split}` is not added
            // as a property on any object on these prototype chains. We detect
            // `Number.prototype` and `String.prototype` by checking for a prototype
            // that is a JSPrimitiveWrapper. This is a safe approximation. Using
            // JSPrimitiveWrapper as prototype should be sufficiently rare.
            if Map::is_prototype_map(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ) && (IsJSPrimitiveWrapper_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
                || IsJSObjectPrototype(receiver.internal_op_deref_const_6bcd5().base))
            {
                Protectors::InvalidateNumberStringNotRegexpLike(isolate);
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.to_primitive_symbol().base.base.base)
        {
            if !Protectors::IsStringWrapperToPrimitiveIntact(isolate) {
                return;
            }
            if Isolate::IsInCreationContext(
                isolate,
                receiver.internal_op_deref_const_6bcd5(),
                Context::INITIAL_STRING_PROTOTYPE_INDEX,
            ) || Isolate::IsInCreationContext(
                isolate,
                receiver.internal_op_deref_const_6bcd5(),
                Context::INITIAL_OBJECT_PROTOTYPE_INDEX,
            ) || IsStringWrapper_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
            {
                Protectors::InvalidateStringWrapperToPrimitive(isolate);
            }
        } else if name.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(roots.valueOf_string().base.base.base) {
            if !Protectors::IsStringWrapperToPrimitiveIntact(isolate) {
                return;
            }
            if Isolate::IsInCreationContext(
                isolate,
                receiver.internal_op_deref_const_6bcd5(),
                Context::INITIAL_STRING_PROTOTYPE_INDEX,
            ) || IsStringWrapper_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
            {
                Protectors::InvalidateStringWrapperToPrimitive(isolate);
            }
        }
    }

    pub unsafe fn PrepareForDataProperty(this: *mut Self, value: DirectHandle<Object>) {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        let holder = Self::GetHolder::<JSReceiver>(this);
        // We are not interested in tracking constness of a JSProxy's direct
        // properties.
        if IsJSProxy_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
            return;
        }
        if Self::IsElement_Tagged_JSReceiver(this, holder.internal_op_deref_const_6bcd5()) {
            let holder_obj = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                holder,
                SourceLocation::CurrentIfDebug(),
            );
            let kind = JSObject::GetElementsKind(holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let mut to = Object::OptimalElementsKind(value.internal_op_deref_const_1a7e3());
            if IsHoleyElementsKind(kind) {
                to = GetHoleyElementsKind(to);
            }
            to = GetMoreGeneralElementsKind(kind, to);
            if kind != to {
                JSObject::TransitionElementsKind(Self::isolate(this), holder_obj, to);
            }
            // Copy the backing store if it is copy-on-write.
            if IsSmiOrObjectElementsKind(to) || IsSealedElementsKind(to) || IsNonextensibleElementsKind(to) {
                JSObject::EnsureWritableFastElements(Self::isolate(this), holder_obj);
            }
            return;
        }
        if IsJSGlobalObject_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
            let dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSGlobalObject::global_dictionary(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSGlobalObject>(
                        holder.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                ),
                Self::isolate(this),
            );
            let cell = DirectHandle::<PropertyCell>::internal_new_T_Isolate_ptr_439a9(
                GlobalDictionary::CellAt(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Self::dictionary_entry(this),
                ),
                Self::isolate(this),
            );
            (*this).property_details_ =
                PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            PropertyCell::PrepareForAndSetValue(
                Self::isolate(this),
                dictionary,
                Self::dictionary_entry(this),
                value,
                (*this).property_details_,
            );
            return;
        }
        let mut new_constness = property_constness::kConst;
        if Self::constness(this) == property_constness::kConst {
            // Check that current value matches new value otherwise we should make
            // the property mutable.
            if JSReceiver::HasFastProperties(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                if !Self::CanStayConst(this, value.internal_op_deref_const_1a7e3()) {
                    new_constness = property_constness::kMutable;
                }
            }
        }
        if !JSReceiver::HasFastProperties(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return;
        }
        let holder_obj =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(holder, SourceLocation::CurrentIfDebug());
        let old_map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).isolate_,
        );
        let mut new_map = Map::Update((*this).isolate_, DirectHandle::<Map>::internal_new_T_674_f08ef(old_map));
        if !Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // fast -> fast
            new_map = Map::PrepareForDataProperty(
                Self::isolate(this),
                new_map,
                Self::descriptor_number(this),
                new_constness,
                value,
            );
            if old_map.base.is_identical_to_T::<Map>(new_map) {
                // Update the property details if the representation was None.
                if Self::constness(this) != new_constness || Self::representation(this).IsNone() {
                    (*this).property_details_ = DescriptorArray::GetDetails(
                        Map::instance_descriptors(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow(),
                        Self::descriptor_number(this),
                    );
                }
                return;
            }
        }
        // We should only get here if the new_map is different from the old map,
        // otherwise we would have fallen through to the is_identical_to check above.
        JSObject::MigrateToMap((*this).isolate_, holder_obj, new_map, 0);
        Self::ReloadPropertyInformation_0(this);
        // If we transitioned from fast to slow and the property changed from kConst
        // to kMutable, then this change in the constness is indicated by neither the
        // old or the new map. We need to update the constness ourselves.
    }

    pub unsafe fn ReconfigureDataProperty(
        this: *mut Self,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        let holder = Self::GetHolder::<JSReceiver>(this);
        if IsWasmObject_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        // Property details can never change for private properties.
        if IsJSProxy_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
            return;
        }
        let holder_obj =
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(holder, SourceLocation::CurrentIfDebug());
        if Self::IsElement_Tagged_JSReceiver(this, holder.internal_op_deref_const_6bcd5()) {
            let elements = DirectHandle::<FixedArrayBase>::internal_new_T_Isolate_ptr_439a9(
                JSObject::elements(holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                Self::isolate(this),
            );
            let this_1 =
                JSObject::GetElementsAccessor(holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            ((**(this_1 as *const *const ElementsAccessor_vtable)).Reconfigure)(
                this_1,
                (*this).isolate_,
                rt::same_bytes(holder_obj),
                rt::same_bytes(elements),
                rt::same_bytes((*this).number_),
                rt::same_bytes(value),
                attributes,
            );
            Self::ReloadPropertyInformation_1(this);
        } else if JSReceiver::HasFastProperties(
            holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                HeapObject::map(holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                (*this).isolate_,
            );
            // Force mutable to avoid changing constant value by reconfiguring
            // kData -> kAccessor -> kData.
            let mut new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
                (*this).isolate_,
                old_map,
                Self::descriptor_number(this),
                property_kind::kData,
                attributes,
                property_constness::kMutable,
            ));
            if !Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                // Make sure that the data property has a compatible representation.
                // TODO(leszeks): Do this as part of ReconfigureExistingProperty.
                new_map = Map::PrepareForDataProperty(
                    Self::isolate(this),
                    new_map,
                    Self::descriptor_number(this),
                    property_constness::kMutable,
                    value,
                );
            }
            JSObject::MigrateToMap((*this).isolate_, holder_obj, new_map, 0);
            Self::ReloadPropertyInformation_0(this);
        }
        if !Self::IsElement_Tagged_JSReceiver(this, holder.internal_op_deref_const_6bcd5())
            && !JSReceiver::HasFastProperties(
                holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            )
        {
            if Map::is_prototype_map(
                HeapObject::map(holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ) && ((((*this).property_details_.attributes() & READ_ONLY) == 0 && (attributes & READ_ONLY) != 0)
                || ((*this).property_details_.attributes() & DONT_ENUM) != (attributes & DONT_ENUM))
            {
                // Invalidate prototype validity cell when a property is reconfigured
                // from writable to read-only as this may invalidate transitioning store
                // IC handlers.
                // Invalidate prototype validity cell when a property changes
                // enumerability to clear the prototype chain enum cache.
                JSObject::InvalidatePrototypeChains(HeapObject::map(
                    holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                ));
            }
            if IsJSGlobalObject_Tagged_HeapObject(holder_obj.internal_op_deref_const_6bcd5().base) {
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                    property_kind::kData,
                    attributes,
                    property_cell_type::kMutable,
                    0,
                );
                let dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                    JSGlobalObject::global_dictionary(
                        internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                            holder_obj.internal_op_deref_const_6bcd5(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        kAcquireLoad,
                    ),
                    Self::isolate(this),
                );
                let cell = DirectHandle::<PropertyCell>::internal_new_T_674_f08ef(PropertyCell::PrepareForAndSetValue(
                    Self::isolate(this),
                    dictionary,
                    Self::dictionary_entry(this),
                    value,
                    details,
                ));
                (*this).property_details_ =
                    PropertyCell::property_details(cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            } else {
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    attributes,
                    property_constness::kMutable,
                    0,
                );
                let dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                    JSReceiver::property_dictionary(
                        holder_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    ),
                    Self::isolate(this),
                );
                let original_details =
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                        DirectHandle<Name>,
                        { NameDictionary::kEntryDetailsIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        Self::dictionary_entry(this),
                    );
                let enumeration_index = original_details.dictionary_index();
                details = details.set_index(enumeration_index);
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_14abb::<{ NameDictionary::kEntryValueIndex }, DirectHandle<Name>, { NameDictionary::kEntryDetailsIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, Self::dictionary_entry(this), Tagged_Object::new_TaggedImpl_1_usize(Self::name(this).internal_op_deref_const_6bcd5().base.base), value.internal_op_deref_const_1a7e3(), details);
                (*this).property_details_ = details;
            }
            (*this).state_ = Self::DATA;
        }
        Self::WriteDataValue(this, value, true);
    }

    /// Can only be called when the receiver is a JSObject, or when the name is a
    /// private field, otherwise JSProxy has to be handled via a trap.
    /// Adding properties to primitive values is not observable.
    pub unsafe fn PrepareTransitionToDataProperty(
        this: *mut Self,
        receiver: DirectHandle_Union_JSObject_JSProxy,
        value: DirectHandle<Object>,
        mut attributes: PropertyAttributes,
        store_origin: StoreOrigin,
    ) {
        if (*this).state_ == Self::TRANSITION {
            return;
        }
        if !Self::IsElement(this)
            && Name::IsAnyPrivate(Self::name_for_transition(this).op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            attributes = attributes | DONT_ENUM;
        }
        let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_98e75().base.op_arrow()),
            (*this).isolate_,
        );
        // Migrate to the newest map before storing the property.
        map = Map::Update(Self::isolate(this), map);
        // Dictionary maps can always have additional data properties.
        if Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            (*this).state_ = Self::TRANSITION;
            if IsJSGlobalObjectMap(map.internal_op_deref_const_6bcd5()) {
                // Don't set enumeration index (it will be set during value store).
                (*this).property_details_ = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                    property_kind::kData,
                    attributes,
                    PropertyCell::InitialType((*this).isolate_, value.internal_op_deref_const_1a7e3()),
                    0,
                );
                (*this).transition_ = DirectHandle_Union_Map_PropertyCell::internal_new_T_674_84c5b::<PropertyCell>(
                    Factory::NewPropertyCell(
                        Isolate::factory((*this).isolate_),
                        Self::name_for_transition(this),
                        (*this).property_details_,
                        value,
                        allocation_type::kOld,
                    ),
                );
                (*this).has_property_ = true;
            } else {
                // Don't set enumeration index (it will be set during value store).
                (*this).property_details_ = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    attributes,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    0,
                );
                (*this).transition_ = DirectHandle_Union_Map_PropertyCell::new_T_669::<Map>(map);
            }
            return;
        }
        let transition = Map::TransitionToDataProperty(
            (*this).isolate_,
            map,
            Self::name_for_transition(this),
            value,
            attributes,
            property_constness::kConst,
            store_origin,
        );
        (*this).state_ = Self::TRANSITION;
        (*this).transition_ = DirectHandle_Union_Map_PropertyCell::new_T_669::<Map>(transition);
        if Map::is_dictionary_map(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Don't set enumeration index (it will be set during value store).
            (*this).property_details_ = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                attributes,
                PropertyDetails::kConstIfDictConstnessTracking,
                0,
            );
        } else {
            (*this).property_details_ =
                Map::GetLastDescriptorDetails(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            (*this).has_property_ = true;
        }
    }

    pub unsafe fn ApplyTransitionToDataProperty(
        this: *mut Self,
        receiver: DirectHandle_Union_JSObject_JSProxy,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        (*this).holder_ = DirectHandle::<JSReceiver>::new_T_669::<internal_Union_e13b5<JSObject, JSProxy>>(receiver);
        if IsJSGlobalObject_Tagged_HeapObject(receiver.internal_op_deref_const_5a375().base) {
            JSObject::InvalidatePrototypeChains(HeapObject::map(
                receiver.op_arrow().internal_op_arrow_const_98e75().base.op_arrow(),
            ));
            // Install a property cell.
            let global = internal_Cast_T_SourceLocation_520_cef79::<
                internal_Union_e13b5<JSObject, JSProxy>,
                JSGlobalObject,
            >(receiver, SourceLocation::CurrentIfDebug());
            let mut dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSGlobalObject::global_dictionary(
                    global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                ),
                (*this).isolate_,
            );
            if !BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::Add_DirectHandle_DirectHandle_GlobalDictionary((*this).isolate_, dictionary, Self::name(this), DirectHandle::<Object>::new_T_669::<PropertyCell>(Self::transition_cell(this)), (*this).property_details_, &raw mut (*this).number_).internal_To_T_const_289_0bbc7(&raw mut dictionary) {
                return v8_Nothing_135_9b137();
            }
            JSGlobalObject::set_global_dictionary(
                global.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dictionary.internal_op_deref_const_6bcd5(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            // Reload details containing proper enumeration index value.
            (*this).property_details_ = PropertyCell::property_details(
                Self::transition_cell(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            );
            (*this).has_property_ = true;
            (*this).state_ = Self::DATA;
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let transition = Self::transition_map(this);
        let simple_transition = Map::GetBackPointer(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .op_eq::<1>(HeapObject::map(receiver.op_arrow().internal_op_arrow_const_98e75().base.op_arrow()).base.base);
        if (*this).configuration_ == Self::DEFAULT
            && !Map::is_dictionary_map(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && !Map::is_prototype_map(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && !Map::IsPrototypeValidityCellValid(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            // Only LookupIterator instances with DEFAULT (full prototype chain)
            // configuration can produce valid transition handler maps.
            // Note that it doesn't make sense to prepare a fast property transition
            // handler for prototype maps because they are not going to be reused
            // anyway.
            let validity_cell =
                DirectHandle_Union_Smi_Cell::internal_new_T_674_f08ef(Map::GetOrCreatePrototypeChainValidityCell(
                    transition,
                    Self::isolate(this),
                    std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
                ));
            Map::set_prototype_validity_cell(
                transition.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                validity_cell.internal_op_deref_const_8c205(),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if !IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_5a375().base) {
            JSObject::MigrateToMap(
                (*this).isolate_,
                internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<JSObject, JSProxy>, JSObject>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                ),
                transition,
                0,
            );
        }
        if simple_transition {
            (*this).number_ = Map::LastAdded(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            (*this).property_details_ =
                Map::GetLastDescriptorDetails(transition.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            (*this).state_ = Self::DATA;
        } else if Map::is_dictionary_map(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_98e75().base.op_arrow()).op_arrow(),
        ) {
            if Map::is_prototype_map(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_98e75().base.op_arrow()).op_arrow(),
            ) && IsJSObject_Tagged_HeapObject(receiver.internal_op_deref_const_5a375().base)
            {
                JSObject::InvalidatePrototypeChains(HeapObject::map(
                    receiver.op_arrow().internal_op_arrow_const_98e75().base.op_arrow(),
                ));
            }
            let mut dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                JSReceiver::property_dictionary(
                    internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<JSObject, JSProxy>, JSReceiver>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                ),
                (*this).isolate_,
            );
            if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_DirectHandle(
                Self::isolate(this),
                dictionary,
                Self::name(this),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<UninitializedHole>(
                    FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
                (*this).property_details_,
                &raw mut (*this).number_,
            )
            .internal_To_T_const_289_0bbc7(&raw mut dictionary)
            {
                return v8_Nothing_135_9b137();
            }
            JSReceiver::SetProperties(
                internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<JSObject, JSProxy>, JSReceiver>(
                    receiver,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                <internal_Tagged_351e1<Union_e133>>::internal_new_T_674_418ab::<NameDictionary>(
                    dictionary.internal_op_deref_const_6bcd5(),
                ),
            );
            // TODO(pthier): Add flags to swiss dictionaries.
            if Name::IsInteresting(
                Self::name(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::isolate(this),
            ) {
                NameDictionary::set_may_have_interesting_properties(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    true,
                );
            }
            // Reload details containing proper enumeration index value.
            (*this).property_details_ =
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                    DirectHandle<Name>,
                    { NameDictionary::kEntryDetailsIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    (*this).number_,
                );
            (*this).has_property_ = true;
            (*this).state_ = Self::DATA;
        } else {
            Self::ReloadPropertyInformation_0(this);
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn Delete(this: *mut Self) {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        let holder = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSReceiver>(
            (*this).holder_,
            SourceLocation::CurrentIfDebug(),
        );
        if Self::IsElement_Tagged_JSReceiver(this, holder.internal_op_deref_const_6bcd5()) {
            let object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                holder,
                SourceLocation::CurrentIfDebug(),
            );
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            ((**(accessor as *const *const ElementsAccessor_vtable)).Delete)(
                accessor,
                (*this).isolate_,
                rt::same_bytes(object),
                rt::same_bytes((*this).number_),
            );
        } else {
            let is_prototype_map = Map::is_prototype_map(
                HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            let mode: PropertyNormalizationMode =
                if is_prototype_map { KEEP_INOBJECT_PROPERTIES } else { CLEAR_INOBJECT_PROPERTIES };
            if JSReceiver::HasFastProperties(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                JSObject::NormalizeProperties(
                    (*this).isolate_,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                        holder,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    mode,
                    0,
                    c"DeletingProperty".as_ptr(),
                );
                Self::ReloadPropertyInformation_0(this);
            }
            JSReceiver::DeleteNormalizedProperty(holder, Self::dictionary_entry(this));
            if IsJSObject_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
                JSObject::ReoptimizeIfPrototype(internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                    holder,
                    SourceLocation::CurrentIfDebug(),
                ));
            }
        }
        (*this).state_ = Self::NOT_FOUND;
    }

    pub unsafe fn TransitionToAccessorProperty(
        this: *mut Self,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
        mut attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        // Can only be called when the receiver is a JSObject. JSProxy has to be
        // handled via a trap. Adding properties to primitive values is not
        // observable.
        let receiver = Self::GetStoreTarget::<JSObject>(this);
        if !Self::IsElement(this)
            && Name::IsAnyPrivate(Self::name(this).op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            attributes = attributes | DONT_ENUM;
        }
        if !Self::IsElement_Tagged_JSReceiver(
            this,
            <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_2b277::<JSObject>(
                receiver.internal_op_deref_const_6bcd5(),
            ),
        ) && !Map::is_dictionary_map(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        ) {
            let old_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                (*this).isolate_,
            );
            if !(*this).holder_.is_identical_to_711::<JSObject>(receiver) {
                (*this).holder_ = DirectHandle::<JSReceiver>::new_T_669::<JSObject>(receiver);
                (*this).state_ = Self::NOT_FOUND;
            } else if (*this).state_ == Self::INTERCEPTOR {
                Self::LookupInRegularHolder_0(
                    this,
                    old_map.internal_op_deref_const_6bcd5(),
                    (*this).holder_.internal_op_deref_const_6bcd5(),
                );
            }
            // The case of IsFound() && number_.is_not_found() can occur for
            // interceptors.
            let new_map = Map::TransitionToAccessorProperty(
                (*this).isolate_,
                old_map,
                (*this).name_,
                (*this).number_,
                getter,
                setter,
                attributes,
            );
            let simple_transition = Map::GetBackPointer(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.op_eq::<1>(HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).base.base);
            JSObject::MigrateToMap((*this).isolate_, receiver, new_map, 0);
            if simple_transition {
                (*this).number_ = Map::LastAdded(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                (*this).property_details_ =
                    Map::GetLastDescriptorDetails(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                (*this).state_ = Self::ACCESSOR;
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
            Self::ReloadPropertyInformation_0(this);
            if !Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
        }
        let mut pair = DirectHandle::<AccessorPair>::new();
        if Self::state(this) == Self::ACCESSOR
            && TryCast_AccessorPair_Object_DirectHandle(Self::GetAccessors(this), &raw mut pair)
        {
            // If the component and attributes are identical, nothing has to be done.
            if AccessorPair::Equals(
                pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                getter.internal_op_deref_const_1a7e3(),
                setter.internal_op_deref_const_1a7e3(),
            ) {
                if Self::property_details(this).attributes() == attributes {
                    if !Self::IsElement_Tagged_JSReceiver(
                        this,
                        <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_2b277::<JSObject>(
                            receiver.internal_op_deref_const_6bcd5(),
                        ),
                    ) {
                        JSObject::ReoptimizeIfPrototype(receiver);
                    }
                    return v8_Just_T_148_b0ff5::<bool>(true);
                }
            } else {
                pair = AccessorPair::Copy_(Self::isolate(this), pair);
                AccessorPair::SetComponents(
                    pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    getter.internal_op_deref_const_1a7e3(),
                    setter.internal_op_deref_const_1a7e3(),
                );
            }
        } else {
            pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewAccessorPair_f605e(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            AccessorPair::SetComponents(
                pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                getter.internal_op_deref_const_1a7e3(),
                setter.internal_op_deref_const_1a7e3(),
            );
        }
        let result =
            Self::TransitionToAccessorPair(this, DirectHandle::<Object>::new_T_669::<AccessorPair>(pair), attributes);
        result
    }

    pub unsafe fn TransitionToAccessorPair(
        this: *mut Self,
        pair: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        let receiver = Self::GetStoreTarget::<JSObject>(this);
        (*this).holder_ = DirectHandle::<JSReceiver>::new_T_669::<JSObject>(receiver);
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            attributes,
            property_cell_type::kMutable,
            0,
        );
        if Self::IsElement_Tagged_JSReceiver(
            this,
            <internal_Tagged_c3d49<JSReceiver>>::internal_new_T_768_2b277::<JSObject>(
                receiver.internal_op_deref_const_6bcd5(),
            ),
        ) {
            // TODO(verwaest): Move code into the element accessor.
            Isolate::CountUsage((*this).isolate_, crate::include::v8_isolate::Isolate::kIndexAccessor);
            let mut dictionary = JSObject::NormalizeElements((*this).isolate_, receiver);
            dictionary = NumberDictionary::Set_DirectHandle(
                (*this).isolate_,
                dictionary,
                Self::array_index(this),
                pair,
                receiver,
                details,
            );
            JSObject::RequireSlowElements(
                receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dictionary.internal_op_deref_const_6bcd5(),
            );
            if JSObject::HasSlowArgumentsElements(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                let parameter_map = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, SloppyArgumentsElements>(
                    JSObject::elements(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    parameter_map.op_arrow() as *const FixedArrayBase,
                ));
                if (*this).number_.is_found() && (*this).number_.as_uint32() < length {
                    SloppyArgumentsElements::set_mapped_entries(
                        parameter_map.op_arrow(),
                        (*this).number_.as_int() as u32,
                        Tagged_Union_Smi_Hole::internal_new_T_674_d916f::<TheHole>(
                            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).the_hole_value(),
                        ),
                    );
                }
                SloppyArgumentsElements::set_arguments(
                    parameter_map.op_arrow(),
                    Tagged_803d::internal_new_T_674_418ab::<NumberDictionary>(
                        dictionary.internal_op_deref_const_6bcd5(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                JSObject::set_elements(
                    receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    <internal_Tagged_c3d49<FixedArrayBase>>::internal_new_T_768_2b277::<NumberDictionary>(
                        dictionary.internal_op_deref_const_6bcd5(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            Self::ReloadPropertyInformation_1(this);
        } else {
            let mut mode = CLEAR_INOBJECT_PROPERTIES;
            if Map::is_prototype_map(
                HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ) {
                JSObject::InvalidatePrototypeChains(HeapObject::map(
                    receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                ));
                mode = KEEP_INOBJECT_PROPERTIES;
            }
            // Normalize object to make this operation simple.
            JSObject::NormalizeProperties((*this).isolate_, receiver, mode, 0, c"TransitionToAccessorPair".as_ptr());
            if JSObject::SetNormalizedProperty(receiver, (*this).name_, pair, details).v8_IsEmpty_const_ccf13() {
                return v8_Nothing_135_9b137();
            }
            JSObject::ReoptimizeIfPrototype(receiver);
            Self::ReloadPropertyInformation_0(this);
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Returns holder object suitable for Api callbacks - in case the holder is
    /// JSGlobalObject returns respective JSGlobalProxy.
    pub unsafe fn GetHolderForApi(this: *const Self) -> internal_Tagged_c3d49<JSObject> {
        GetHolderForApi(internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            (*this).holder_.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn HolderIsReceiver(this: *const Self) -> bool {
        // Optimization that only works if configuration_ is not mutable.
        if !Self::check_prototype_chain(this) {
            return true;
        }
        (*this)
            .receiver_
            .internal_op_deref_const_8c205()
            .base
            .base
            .op_eq::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base)
    }

    pub unsafe fn HolderIsReceiverOrHiddenPrototype(this: *const Self) -> bool {
        // Optimization that only works if configuration_ is not mutable.
        if !Self::check_prototype_chain(this) {
            return true;
        }
        if (*this)
            .receiver_
            .internal_op_deref_const_8c205()
            .base
            .base
            .op_eq::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base)
        {
            return true;
        }
        if !IsJSGlobalProxy((*this).receiver_.internal_op_deref_const_8c205().base) {
            return false;
        }
        Map::prototype(
            HeapObject::map(
                internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSGlobalProxy>(
                    (*this).receiver_,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const HeapObject,
            )
            .op_arrow(),
        )
        .base
        .base
        .op_eq::<1>((*this).holder_.internal_op_deref_const_6bcd5().base.base)
    }

    pub unsafe fn FetchValue(
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> DirectHandle<Object> {
        let result: Tagged_Object =
            if Self::IsElement_Tagged_JSReceiver(this, (*this).holder_.internal_op_deref_const_6bcd5()) {
                let holder = Self::GetHolder::<JSObject>(this);
                let accessor =
                    JSObject::GetElementsAccessor(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                return DirectHandle::<Object>::internal_new_T_674_f08ef(((**(accessor
                    as *const *const ElementsAccessor_vtable))
                    .Get)(
                    accessor,
                    (*this).isolate_,
                    rt::same_bytes(holder),
                    rt::same_bytes((*this).number_),
                ));
            } else if IsJSGlobalObject_Tagged_HeapObject((*this).holder_.internal_op_deref_const_6bcd5().base) {
                let holder = Self::GetHolder::<JSGlobalObject>(this);
                GlobalDictionary::ValueAt(
                    JSGlobalObject::global_dictionary(
                        holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        kAcquireLoad,
                    )
                    .op_arrow(),
                    Self::dictionary_entry(this),
                )
            } else if !JSReceiver::HasFastProperties(
                (*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ) {
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    JSReceiver::property_dictionary(
                        (*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    Self::dictionary_entry(this),
                )
            } else if (*this).property_details_.location() == property_location::kField {
                let holder = Self::GetHolder::<JSObject>(this);
                let field_index = FieldIndex::ForDetails(
                    HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                    (*this).property_details_,
                );
                if !*StrongAlias::<AllowAllocationTag, bool>::to_bool_ref(&raw const allow_allocation)
                    && field_index.is_double()
                {
                    return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                    );
                }
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(JSObject::FastPropertyAt(
                    (*this).isolate_,
                    holder,
                    (*this).property_details_.representation(),
                    field_index,
                ));
            } else {
                DescriptorArray::GetStrongValue(
                    Map::instance_descriptors(
                        HeapObject::map(
                            (*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                    Self::descriptor_number(this),
                )
            };
        direct_handle_Object(result, (*this).isolate_)
    }

    pub unsafe fn CanStayConst(this: *const Self, value: Tagged_Object) -> bool {
        if IsUninitializedHole(value) {
            // Storing uninitialized value means that we are preparing for a computed
            // property value in an object literal. The initializing store will follow
            // and it will properly update constness based on the actual value.
            return true;
        }
        let holder = Self::GetHolder::<JSObject>(this);
        let field_index = FieldIndex::ForDetails(
            HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).property_details_,
        );
        if (*this).property_details_.representation().IsDouble() {
            if !IsNumber(value) {
                return false;
            }
            let current_value =
                JSObject::RawFastPropertyAt(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(), field_index)
                    .base;
            // Only allow initializing stores to uninitialized heap numbers
            // to stay constant.
            if IsUninitializedHeapNumber(current_value) {
                return true;
            }
            return false;
        }
        let current_value =
            JSObject::RawFastPropertyAt(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(), field_index).base;
        IsUninitializedHole(current_value)
    }

    pub unsafe fn DictCanStayConst(this: *const Self, value: Tagged_Object) -> bool {
        if IsUninitializedHole(value) {
            // Storing uninitialized value means that we are preparing for a computed
            // property value in an object literal. The initializing store will follow
            // and it will properly update constness based on the actual value.
            return true;
        }
        let holder = Self::GetHolder::<JSReceiver>(this);
        let dict = JSReceiver::property_dictionary(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let current_value = Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAt_InternalIndex_cb55b::<
            { NameDictionary::kEntryValueIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            Self::dictionary_entry(this),
        );
        IsUninitializedHole(current_value)
    }

    pub unsafe fn GetFieldDescriptorIndex(this: *const Self) -> InternalIndex { Self::descriptor_number(this) }

    pub unsafe fn GetAccessorIndex(this: *const Self) -> InternalIndex { Self::descriptor_number(this) }

    pub unsafe fn GetFieldIndex(this: *const Self) -> FieldIndex {
        FieldIndex::ForDetails(
            HeapObject::map((*this).holder_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            (*this).property_details_,
        )
    }

    pub unsafe fn GetPropertyCell(this: *const Self) -> DirectHandle<PropertyCell> {
        let holder = Self::GetHolder::<JSGlobalObject>(this);
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<PropertyCell>(
            GlobalDictionary::CellAt(
                JSGlobalObject::global_dictionary(
                    holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kAcquireLoad,
                )
                .op_arrow(),
                Self::dictionary_entry(this),
            ),
            (*this).isolate_,
        )
    }

    pub unsafe fn GetAccessors(this: *const Self) -> DirectHandle<Object> {
        fetch(this, rt::bit_cast::<bool, StrongAlias<AllowAllocationTag, bool>>(true))
    }

    pub unsafe fn GetStringPropertyValue(
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<Object> {
        if Self::IsElement(this) {
            let string = internal_Cast_T_SourceLocation_520_cef79::<JSAny, String_>(
                (*this).lookup_start_object_,
                SourceLocation::CurrentIfDebug(),
            );
            // The state guarantees that it's an access within bounds.
            return Handle::<Object>::new_T_172::<String_>(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    String_::Get(
                        String_::Flatten_String__DirectHandle((*this).isolate_, string, allocation_type::kYoung)
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        (*this).index_ as u32,
                    ),
                ),
            );
        }
        // The state guarantees that it's a lookup of "length" property.
        let length = String_::length(
            internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(
                (*this).lookup_start_object_.internal_op_deref_const_8c205(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        const { assert!(String_::kMaxLength < Smi::kMaxValue as u32) };
        Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(length as i32), (*this).isolate_))
    }

    pub unsafe fn GetDataValue(
        this: *const Self,
        allow_allocation: StrongAlias<AllowAllocationTag, bool>,
    ) -> Handle<Object> {
        rt::bit_cast(fetch(this, allow_allocation))
    }

    pub unsafe fn WriteDataValue(this: *mut Self, value: DirectHandle<Object>, initializing_store: bool) {
        // WriteDataValueToWasmObject() must be used instead for writing to
        // WasmObjects.
        let holder = Self::GetHolder::<JSReceiver>(this);
        if Self::IsElement_Tagged_JSReceiver(this, holder.internal_op_deref_const_6bcd5()) {
            let object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                holder,
                SourceLocation::CurrentIfDebug(),
            );
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            ((**(accessor as *const *const ElementsAccessor_vtable)).Set)(
                accessor,
                rt::same_bytes(object),
                rt::same_bytes((*this).number_),
                rt::same_bytes(value.internal_op_deref_const_1a7e3()),
            );
        } else if JSReceiver::HasFastProperties(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            if (*this).property_details_.location() == property_location::kField {
                // Check that in case of PropertyConstness::kConst field the existing
                // value is equal to |value| or uninitialized.
                JSObject::WriteToField(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                        holder.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    Self::descriptor_number(this),
                    (*this).property_details_,
                    value.internal_op_deref_const_1a7e3(),
                );
            }
        } else if !IsJSGlobalObject_Tagged_HeapObject(holder.internal_op_deref_const_6bcd5().base) {
            // Check similar to fast mode case above.
            let dictionary =
                JSReceiver::property_dictionary(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            Dictionary::<NameDictionary, NameDictionaryShape>::internal_ValueAtPut_InternalIndex_Tagged_Object_WriteBarrierMode_61805::<{ NameDictionary::kEntryValueIndex }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, Self::dictionary_entry(this), value.internal_op_deref_const_1a7e3(), UPDATE_WRITE_BARRIER);
        }
    }

    pub unsafe fn SkipInterceptor_0(this: *mut Self, holder: internal_Tagged_c3d49<JSObject>) -> bool {
        let info = Self::GetInterceptor_0(this, holder);
        if IsSymbol_Tagged_HeapObject((*this).name_.internal_op_deref_const_6bcd5().base)
            && !InterceptorInfo::can_intercept_symbols(info.op_arrow())
        {
            return true;
        }
        if InterceptorInfo::non_masking(info.op_arrow()) {
            let on_1 = (*this).interceptor_state_;
            match on_1 {
                lookup_iterator_interceptor_state::kUninitialized
                | lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty
                | lookup_iterator_interceptor_state::kSkipNonMasking => {
                    if on_1 == lookup_iterator_interceptor_state::kUninitialized {
                        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kSkipNonMasking;
                    }
                    return true;
                }
                lookup_iterator_interceptor_state::kProcessNonMasking => return false,
                _ => {}
            }
        }
        (*this).interceptor_state_ == lookup_iterator_interceptor_state::kProcessNonMasking
    }

    pub unsafe fn SkipInterceptor_1(this: *mut Self, holder: internal_Tagged_c3d49<JSObject>) -> bool {
        let info = Self::GetInterceptor_1(this, holder);
        if InterceptorInfo::non_masking(info.op_arrow()) {
            let on_1 = (*this).interceptor_state_;
            match on_1 {
                lookup_iterator_interceptor_state::kUninitialized
                | lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty
                | lookup_iterator_interceptor_state::kSkipNonMasking => {
                    if on_1 == lookup_iterator_interceptor_state::kUninitialized {
                        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kSkipNonMasking;
                    }
                    return true;
                }
                lookup_iterator_interceptor_state::kProcessNonMasking => return false,
                _ => {}
            }
        }
        (*this).interceptor_state_ == lookup_iterator_interceptor_state::kProcessNonMasking
    }

    #[inline]
    pub unsafe fn NextHolder(this: *mut Self, map: internal_Tagged_c3d49<Map>) -> internal_Tagged_c3d49<JSReceiver> {
        if Map::prototype(map.op_arrow())
            .base
            .base
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).null_value().base.base.base)
        {
            return <internal_Tagged_c3d49<JSReceiver>>::new();
        }
        let check_prototype_chain = Self::check_prototype_chain(this)
            || (*this).interceptor_state_ == lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty;
        if !check_prototype_chain && !IsJSGlobalProxyMap(map) {
            return <internal_Tagged_c3d49<JSReceiver>>::new();
        }
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
            Map::prototype(map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NotFound_Tagged_JSReceiver(
        this: *const Self,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        if !IsJSTypedArray_Tagged_HeapObject(holder.base) {
            return Self::NOT_FOUND;
        }
        if Self::IsElement(this) {
            return Self::TYPED_ARRAY_INDEX_NOT_FOUND;
        }
        if !IsString_Tagged_HeapObject((*this).name_.internal_op_deref_const_6bcd5().base) {
            return Self::NOT_FOUND;
        }
        if IsSpecialIndex(internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(
            (*this).name_.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        )) {
            Self::TYPED_ARRAY_INDEX_NOT_FOUND
        } else {
            Self::NOT_FOUND
        }
    }
}

pub unsafe fn HasInterceptor_0(map: internal_Tagged_c3d49<Map>, index: usize) -> bool {
    Map::has_named_interceptor(map.op_arrow())
}

pub unsafe fn HasInterceptor_1(map: internal_Tagged_c3d49<Map>, index: usize) -> bool {
    if index > JSObject::kMaxElementIndex as usize {
        // There is currently no way to install interceptors on an object with
        // typed array elements.
        return Map::has_named_interceptor(map.op_arrow());
    }
    Map::has_indexed_interceptor(map.op_arrow())
}

impl LookupIterator {
    pub unsafe fn LookupInSpecialHolder_0(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        let on_1 = (*this).state_;
        match on_1 {
            Self::NOT_FOUND | Self::ACCESS_CHECK | Self::INTERCEPTOR | Self::MODULE_NAMESPACE => {
                'case: {
                    'case2: {
                        'case3: {
                            match on_1 {
                                Self::NOT_FOUND => {}
                                Self::ACCESS_CHECK => break 'case3,
                                Self::INTERCEPTOR => break 'case2,
                                _ => break 'case,
                            }
                            if IsJSProxyMap(map) {
                                if !Name::IsAnyPrivate(
                                    (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                ) {
                                    return Self::JSPROXY;
                                }
                            }
                            if IsJSModuleNamespaceMap(map) {
                                if !Name::IsAnyPrivate(
                                    (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                ) {
                                    return Self::MODULE_NAMESPACE;
                                }
                            }
                            if IsAnyWasmObjectMap(map) {
                                return Self::WASM_OBJECT;
                            }
                            if Map::is_access_check_needed(map.op_arrow()) {
                                if !Name::IsPrivateInternal(
                                    (*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                ) {
                                    return Self::ACCESS_CHECK;
                                }
                            }
                        }
                        if Self::check_interceptor(this)
                            && HasInterceptor_0(map, (*this).index_)
                            && !Self::SkipInterceptor_0(
                                this,
                                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                                    holder,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            )
                        {
                            if !Name::IsAnyPrivate((*this).name_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            {
                                return Self::INTERCEPTOR;
                            }
                        }
                    }
                    if IsJSGlobalObjectMap(map) && !Self::is_js_array_element(this, false) {
                        let dict = JSGlobalObject::global_dictionary(
                            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSGlobalObject>(
                                holder,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            kAcquireLoad,
                        );
                        (*this).number_ =
                            HashTable::<GlobalDictionary, GlobalDictionaryShape>::FindEntry_Isolate_DirectHandle_Name(
                                dict.op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                                Self::isolate(this),
                                (*this).name_,
                            );
                        if (*this).number_.is_not_found() {
                            return Self::NOT_FOUND;
                        }
                        let cell = GlobalDictionary::CellAt(dict.op_arrow(), (*this).number_);
                        if IsPropertyCellHole(PropertyCell::value(cell.op_arrow())) {
                            return Self::NOT_FOUND;
                        }
                        (*this).property_details_ = PropertyCell::property_details(cell.op_arrow());
                        (*this).has_property_ = true;
                        match (*this).property_details_.kind() {
                            property_kind::kData => return Self::DATA,
                            property_kind::kAccessor => return Self::ACCESSOR,
                            _ => {}
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                return Self::LookupInRegularHolder_0(this, map, holder);
            }
            Self::ACCESSOR | Self::DATA | Self::WASM_OBJECT => return Self::NOT_FOUND,
            Self::TYPED_ARRAY_INDEX_NOT_FOUND | Self::JSPROXY | Self::TRANSITION | Self::STRING_LOOKUP_START_OBJECT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LookupInSpecialHolder_1(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        let on_1 = (*this).state_;
        match on_1 {
            Self::NOT_FOUND | Self::ACCESS_CHECK | Self::INTERCEPTOR | Self::MODULE_NAMESPACE => {
                'case: {
                    'case2: {
                        'case3: {
                            match on_1 {
                                Self::NOT_FOUND => {}
                                Self::ACCESS_CHECK => break 'case3,
                                Self::INTERCEPTOR => break 'case2,
                                _ => break 'case,
                            }
                            if IsJSProxyMap(map) {
                                return Self::JSPROXY;
                            }
                            if IsJSModuleNamespaceMap(map) {
                                return Self::MODULE_NAMESPACE;
                            }
                            if IsAnyWasmObjectMap(map) {
                                return Self::WASM_OBJECT;
                            }
                            if Map::is_access_check_needed(map.op_arrow()) {
                                return Self::ACCESS_CHECK;
                            }
                        }
                        if Self::check_interceptor(this)
                            && HasInterceptor_1(map, (*this).index_)
                            && !Self::SkipInterceptor_1(
                                this,
                                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                                    holder,
                                    SourceLocation::CurrentIfDebug(),
                                ),
                            )
                        {
                            return Self::INTERCEPTOR;
                        }
                    }
                    if IsJSGlobalObjectMap(map) && !Self::is_js_array_element(this, true) {
                        let dict = JSGlobalObject::global_dictionary(
                            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSGlobalObject>(
                                holder,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            kAcquireLoad,
                        );
                        (*this).number_ =
                            HashTable::<GlobalDictionary, GlobalDictionaryShape>::FindEntry_Isolate_DirectHandle_Name(
                                dict.op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                                Self::isolate(this),
                                (*this).name_,
                            );
                        if (*this).number_.is_not_found() {
                            return Self::NOT_FOUND;
                        }
                        let cell = GlobalDictionary::CellAt(dict.op_arrow(), (*this).number_);
                        if IsPropertyCellHole(PropertyCell::value(cell.op_arrow())) {
                            return Self::NOT_FOUND;
                        }
                        (*this).property_details_ = PropertyCell::property_details(cell.op_arrow());
                        (*this).has_property_ = true;
                        match (*this).property_details_.kind() {
                            property_kind::kData => return Self::DATA,
                            property_kind::kAccessor => return Self::ACCESSOR,
                            _ => {}
                        }
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                return Self::LookupInRegularHolder_1(this, map, holder);
            }
            Self::ACCESSOR | Self::DATA | Self::WASM_OBJECT => return Self::NOT_FOUND,
            Self::TYPED_ARRAY_INDEX_NOT_FOUND | Self::JSPROXY | Self::TRANSITION | Self::STRING_LOOKUP_START_OBJECT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LookupInRegularHolder_0(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        if !Map::is_dictionary_map(map.op_arrow()) {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            (*this).number_ = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                (*this).isolate_,
                (*this).name_.internal_op_deref_const_6bcd5(),
                map,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ = DescriptorArray::GetDetails(descriptors.op_arrow(), (*this).number_);
        } else {
            let dict = JSReceiver::property_dictionary(holder.op_arrow());
            (*this).number_ = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dict.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                Self::isolate(this),
                (*this).name_,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ =
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                    DirectHandle<Name>,
                    { NameDictionary::kEntryDetailsIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, (*this).number_
                );
        }
        (*this).has_property_ = true;
        match (*this).property_details_.kind() {
            property_kind::kData => return Self::DATA,
            property_kind::kAccessor => return Self::ACCESSOR,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LookupInRegularHolder_1(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        if Self::IsElement_Tagged_JSReceiver(this, holder) {
            let js_object = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                holder,
                SourceLocation::CurrentIfDebug(),
            );
            let accessor = JSObject::GetElementsAccessor(js_object.op_arrow());
            let backing_store = JSObject::elements(js_object.op_arrow());
            (*this).number_ = ((**(accessor as *const *const ElementsAccessor_vtable)).GetEntryForIndex)(
                accessor,
                (*this).isolate_,
                rt::same_bytes(js_object),
                rt::same_bytes(backing_store),
                (*this).index_,
            );
            if (*this).number_.is_not_found() {
                return if IsJSTypedArray_Tagged_HeapObject(holder.base) {
                    Self::TYPED_ARRAY_INDEX_NOT_FOUND
                } else {
                    Self::NOT_FOUND
                };
            }
            (*this).property_details_ = ((**(accessor as *const *const ElementsAccessor_vtable)).GetDetails)(
                accessor,
                rt::same_bytes(js_object),
                rt::same_bytes((*this).number_),
            );
            if Map::has_frozen_elements(map.op_arrow()) {
                (*this).property_details_ = (*this).property_details_.CopyAddAttributes(FROZEN);
            } else if Map::has_sealed_elements(map.op_arrow()) {
                (*this).property_details_ = (*this).property_details_.CopyAddAttributes(SEALED);
            }
        } else if !Map::is_dictionary_map(map.op_arrow()) {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            (*this).number_ = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                (*this).isolate_,
                (*this).name_.internal_op_deref_const_6bcd5(),
                map,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ = DescriptorArray::GetDetails(descriptors.op_arrow(), (*this).number_);
        } else {
            let dict = JSReceiver::property_dictionary(holder.op_arrow());
            (*this).number_ = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dict.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                Self::isolate(this),
                (*this).name_,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ =
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                    DirectHandle<Name>,
                    { NameDictionary::kEntryDetailsIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, (*this).number_
                );
        }
        (*this).has_property_ = true;
        match (*this).property_details_.kind() {
            property_kind::kData => return Self::DATA,
            property_kind::kAccessor => return Self::ACCESSOR,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Test whether the object has an internal marker property.
    /// This is a specialization of function LookupInRegularHolder above
    /// which is tailored to test whether an object has an internal marker
    /// property.
    /// static
    pub unsafe fn HasInternalMarkerProperty(
        isolate: *mut Isolate,
        holder: internal_Tagged_c3d49<JSReceiver>,
        marker: DirectHandle<Symbol>,
    ) -> bool {
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        if Map::is_dictionary_map(map.op_arrow()) {
            let dict = JSReceiver::property_dictionary(holder.op_arrow());
            let entry = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dict.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::new_T_669::<Symbol>(marker),
            );
            entry.is_found()
        } else {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            let entry = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                isolate,
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<Symbol>(
                    marker.internal_op_deref_const_6bcd5(),
                ),
                map,
            );
            entry.is_found()
        }
    }

    pub unsafe fn GetInterceptorForFailedAccessCheck(this: *const Self) -> DirectHandle<InterceptorInfo> {
        // Skip the interceptors for private
        if Self::IsAnyPrivateName(this) {
            return DirectHandle::<InterceptorInfo>::new();
        }
        let access_check_info = AccessCheckInfo::Get(
            (*this).isolate_,
            internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                (*this).holder_,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        if !access_check_info.base.is_null() {
            // There is currently no way to create objects with typed array elements
            // and access checks.
            let interceptor = (if Self::is_js_array_element(this, Self::IsElement(this)) {
                AccessCheckInfo::indexed_interceptor(access_check_info.op_arrow())
            } else {
                AccessCheckInfo::named_interceptor(access_check_info.op_arrow())
            })
            .base;
            if interceptor.base.op_ne::<1>(Tagged_Object::new().base) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InterceptorInfo>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InterceptorInfo>(
                        interceptor,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
            }
        }
        DirectHandle::<InterceptorInfo>::new()
    }

    /// Lookup a 'cached' private property for an accessor.
    /// If not found returns false and leaves the LookupIterator unmodified.
    pub unsafe fn TryLookupCachedProperty_DirectHandle_AccessorPair(
        this: *mut Self,
        accessor: DirectHandle<AccessorPair>,
    ) -> bool {
        Self::LookupCachedProperty(this, accessor)
    }

    pub unsafe fn TryLookupCachedProperty(this: *mut Self) -> bool {
        if Self::state(this) != Self::ACCESSOR {
            return false;
        }
        let accessor_pair = Self::GetAccessors(this);
        IsAccessorPair(accessor_pair.internal_op_deref_const_1a7e3())
            && Self::LookupCachedProperty(
                this,
                internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
                    accessor_pair,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
    }

    pub unsafe fn LookupCachedProperty(this: *mut Self, accessor_pair: DirectHandle<AccessorPair>) -> bool {
        if !Self::HolderIsReceiverOrHiddenPrototype(this) {
            return false;
        }
        if !(*this).lookup_start_object_.is_identical_to_711::<JSAny>((*this).receiver_)
            && !(*this).lookup_start_object_.is_identical_to_711::<JSReceiver>((*this).holder_)
        {
            return false;
        }
        let getter = AccessorPair::getter(accessor_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut maybe_name = FunctionTemplateInfo::TryGetCachedPropertyName(Self::isolate(this), getter);
        if !maybe_name.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        if IsJSFunction(getter) {
            // If the getter was a JSFunction there's no guarantee that the holder
            // actually has a property with the cached name. In that case look it up to
            // make sure.
            rt::local!(it, Self);
            Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                (*this).isolate_,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>((*this).holder_),
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Name>(
                    *__Cr_optional_15d95::<internal_Tagged_c3d49<Name>>::__Cr_value_f7c19(&raw mut maybe_name),
                    (*this).isolate_,
                ),
                Self::DEFAULT,
            );
            if Self::state(it) != Self::DATA {
                return false;
            }
            (*this).name_ = Self::name(it);
        } else {
            (*this).name_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Name>(
                *__Cr_optional_15d95::<internal_Tagged_c3d49<Name>>::__Cr_value_f7c19(&raw mut maybe_name),
                (*this).isolate_,
            );
        }
        // We have found a cached property! Modify the iterator accordingly.
        Self::Restart(this);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(Self::state(this), Self::DATA);
        rt::check!(_cmp, V8_Fatal, c"state() == LookupIterator::DATA");
        true
    }
}

impl ConcurrentLookupIterator {
    pub unsafe fn TryGetOwnCowElement(
        isolate: *mut Isolate,
        array_elements: internal_Tagged_c3d49<FixedArray>,
        elements_kind: ElementsKind,
        array_length: i32,
        index: usize,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        let _cmp = CmpEQImpl_Tagged_Map_ref_d225(
            HeapObject::map(array_elements.op_arrow() as *const HeapObject),
            ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map(),
        );
        rt::check!(_cmp, V8_Fatal, c"array_elements->map() == ReadOnlyRoots(isolate).fixed_cow_array_map()");
        //  ________________________________________
        // ( Check against both JSArray::length and )
        // ( FixedArray::length.                    )
        //  ----------------------------------------
        //         o   ^__^
        //          o  (oo)\_______
        //             (__)\       )\/\
        //                 ||----w |
        //                 ||     ||
        // The former is the source of truth, but due to concurrent reads it may not
        // match the given `array_elements`.
        if index >= array_length as usize {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        if index
            >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                array_elements.op_arrow() as *const FixedArrayBase,
            )) as usize
        {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        let result = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            array_elements.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            index as u32,
        );
        //  ______________________________________
        // ( Filter out holes irrespective of the )
        // ( elements kind.                       )
        //  --------------------------------------
        //         o   ^__^
        //          o  (..)\_______
        //             (__)\       )\/\
        //                 ||----w |
        //                 ||     ||
        // The elements kind may not be consistent with the given elements backing
        // store.
        if result.base.op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base) {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(result)
    }

    pub unsafe fn TryGetOwnConstantElement(
        result_out: *mut Tagged_Object,
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        holder: internal_Tagged_c3d49<JSObject>,
        elements: internal_Tagged_c3d49<FixedArrayBase>,
        elements_kind: ElementsKind,
        index: usize,
    ) -> ConcurrentLookupIterator_Result_ {
        // Own 'constant' elements (PropertyAttributes READ_ONLY|DONT_DELETE) occur in
        // three main cases:
        //
        // 1. Frozen elements: guaranteed constant.
        // 2. Dictionary elements: may be constant.
        // 3. String wrapper elements: guaranteed constant.

        // Interesting field reads below:
        //
        // - elements.length (immutable on FixedArrays).
        // - elements[i] (immutable if constant; be careful around dictionaries).
        // - holder.AsJSPrimitiveWrapper.value.AsString.length (immutable).
        // - holder.AsJSPrimitiveWrapper.value.AsString[i] (immutable).
        // - roots.single_character_string(charcode).

        if IsFrozenElementsKind(elements_kind) {
            if !IsFixedArray_Tagged_HeapObject(elements.base) {
                return Self::kGaveUp;
            }
            let elements_fixed_array = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                elements,
                SourceLocation::CurrentIfDebug(),
            );
            if index
                >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    elements_fixed_array.op_arrow() as *const FixedArrayBase,
                )) as usize
            {
                return Self::kGaveUp;
            }
            let result = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                elements_fixed_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index as u32,
            );
            if IsHoleyElementsKindForRead(elements_kind)
                && result.base.op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base)
            {
                return Self::kNotPresent;
            }
            *result_out = result;
            Self::kPresent
        } else if IsDictionaryElementsKind(elements_kind) {
            if !IsNumberDictionary_Tagged_HeapObject(elements.base) {
                return Self::kGaveUp;
            }
            // TODO(jgruber, v8:7790): Add support. Dictionary elements require racy
            // NumberDictionary lookups. This should be okay in general (slot iteration
            // depends only on the dict's capacity), but 1. we'd need to update
            // NumberDictionary methods to do atomic reads, and 2. the dictionary
            // elements case isn't very important for callers of this function.
            Self::kGaveUp
        } else if IsStringWrapperElementsKind(elements_kind) {
            // In this case we don't care about the actual `elements`. All in-bounds
            // reads are redirected to the wrapped String.

            let js_value = internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSPrimitiveWrapper>(
                holder,
                SourceLocation::CurrentIfDebug(),
            );
            let wrapped_string = internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(
                JSPrimitiveWrapper::value(js_value.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            Self::TryGetOwnChar(
                result_out as *mut internal_Tagged_c3d49<String_>,
                isolate,
                local_isolate,
                wrapped_string,
                index,
            )
        } else {
            Self::kGaveUp
        }
    }

    pub unsafe fn TryGetOwnChar(
        result_out: *mut internal_Tagged_c3d49<String_>,
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        string: internal_Tagged_c3d49<String_>,
        index: usize,
    ) -> ConcurrentLookupIterator_Result_ {
        // The access guard below protects string accesses related to internalized
        // strings.
        // TODO(jgruber): Support other string kinds.
        let string_map = HeapObject::map_AcquireLoadTag(string.op_arrow() as *const HeapObject, kAcquireLoad);
        let type_ = Map::instance_type(string_map.op_arrow());
        if !(IsInternalizedString_InstanceType(type_) || IsThinString_InstanceType(type_)) {
            return Self::kGaveUp;
        }
        let length = String_::length(string.op_arrow());
        if index >= length as usize {
            return Self::kGaveUp;
        }
        let charcode: u16 = {
            rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(access_guard, local_isolate);
            let _access_guard = rt::guard(access_guard);
            String_::Get_SharedStringAccessGuardIfNeeded_ref(string.op_arrow(), index as u32, access_guard)
        };
        if charcode > Latin1::kMaxChar {
            return Self::kGaveUp;
        }
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let value = <internal_Tagged_c3d49<String_>>::internal_new_T_768_ad19d::<String_>(
            roots.single_character_string(charcode as i32),
        );
        *result_out = value;
        Self::kPresent
    }

    pub unsafe fn TryGetPropertyCell(
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        holder: DirectHandle<JSGlobalObject>,
        name: DirectHandle<Name>,
        search_cached_property: ConcurrentLookupIterator_SearchCachedProperty,
    ) -> __Cr_optional_15d95<internal_Tagged_c3d49<PropertyCell>> {
        let holder_map =
            HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        if Map::is_access_check_needed(holder_map.op_arrow()) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
        }
        if Map::has_named_interceptor(holder_map.op_arrow()) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
        }
        let dict = JSGlobalObject::global_dictionary(
            holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        );
        let mut maybe_cell = GlobalDictionary::TryFindPropertyCellForConcurrentLookupIterator(
            dict.op_arrow(),
            isolate,
            name,
            kRelaxedLoad,
        );
        if !maybe_cell.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
        }
        let mut cell =
            *__Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_value_f7c19(&raw mut maybe_cell);
        if PropertyCell::property_details_AcquireLoadTag(cell.op_arrow(), kAcquireLoad).kind()
            == property_kind::kAccessor
        {
            if search_cached_property == concurrent_lookup_iterator_search_cached_property::kNo {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
            }
            let maybe_accessor_pair = PropertyCell::value_AcquireLoadTag(cell.op_arrow(), kAcquireLoad);
            if !IsAccessorPair(maybe_accessor_pair) {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
            }
            let mut maybe_cached_property_name = FunctionTemplateInfo::TryGetCachedPropertyName(
                isolate,
                AccessorPair::getter_AcquireLoadTag(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                        maybe_accessor_pair,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                ),
            );
            if !maybe_cached_property_name.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
            }
            maybe_cell = GlobalDictionary::TryFindPropertyCellForConcurrentLookupIterator(
                dict.op_arrow(),
                isolate,
                direct_handle_T_LocalIsolate_ptr_145::<Name>(
                    *__Cr_optional_15d95::<internal_Tagged_c3d49<Name>>::__Cr_op_deref_67575(
                        &raw mut maybe_cached_property_name,
                    ),
                    local_isolate,
                ),
                kRelaxedLoad,
            );
            if !maybe_cell.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
            }
            cell = *__Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_value_f7c19(&raw mut maybe_cell);
            if PropertyCell::property_details_AcquireLoadTag(cell.op_arrow(), kAcquireLoad).kind()
                != property_kind::kData
            {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_0c043();
            }
        }
        __Cr_optional_15d95::<internal_Tagged_c3d49<PropertyCell>>::__Cr_new_T_389_124fd(cell)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyKey {
    pub name_: DirectHandle<Name>,
    pub index_: usize,
}

impl PropertyKey {
    #[inline]
    pub unsafe fn name(self) -> DirectHandle<Name> { self.name_ }

    #[inline]
    pub unsafe fn index(self) -> usize { self.index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupIterator {
    /// If configuration_ becomes mutable, update
    /// HolderIsReceiverOrHiddenPrototype.
    pub configuration_: LookupIterator_Configuration,
    pub state_: LookupIterator_State,
    pub has_property_: bool,
    pub interceptor_state_: LookupIterator_InterceptorState,
    pub property_details_: PropertyDetails,
    pub isolate_: *mut Isolate,
    pub name_: DirectHandle<Name>,
    pub transition_: DirectHandle_Union_Map_PropertyCell,
    pub receiver_: DirectHandle<JSAny>,
    pub holder_: DirectHandle<JSReceiver>,
    pub lookup_start_object_: DirectHandle<JSAny>,
    pub index_: usize,
    pub number_: InternalIndex,
}

pub type LookupIterator_Configuration = u32;
impl LookupIterator {
    /// Configuration bits.
    pub const kInterceptor: LookupIterator_Configuration = 1 << 0;
    pub const kPrototypeChain: LookupIterator_Configuration = 1 << 1;
    /// Convenience combinations of bits.
    pub const OWN_SKIP_INTERCEPTOR: LookupIterator_Configuration = 0;
    pub const OWN: LookupIterator_Configuration = Self::kInterceptor;
    pub const PROTOTYPE_CHAIN_SKIP_INTERCEPTOR: LookupIterator_Configuration = Self::kPrototypeChain;
    pub const PROTOTYPE_CHAIN: LookupIterator_Configuration = Self::kPrototypeChain | Self::kInterceptor;
    pub const DEFAULT: LookupIterator_Configuration = Self::PROTOTYPE_CHAIN;
}

pub type LookupIterator_State = u32;
impl LookupIterator {
    /// The property was not found by the iterator (this is a terminal state,
    /// iteration should not continue after hitting a not-found state).
    pub const NOT_FOUND: LookupIterator_State = 0;
    /// This is an initial state of a lookup starting from primitive String.
    /// This case requires special handling since String is not a JSReceiver
    /// and we don't want to create a wrapper object just for this case.
    pub const STRING_LOOKUP_START_OBJECT: LookupIterator_State = 1;
    /// Typed arrays have special handling for "canonical numeric index string"
    /// (https://tc39.es/ecma262/#sec-canonicalnumericindexstring), where not
    /// finding such an index (either because of OOB, or because it's not a valid
    /// integer index) immediately returns undefined, without walking the
    /// prototype (https://tc39.es/ecma262/#sec-typedarray-get).
    pub const TYPED_ARRAY_INDEX_NOT_FOUND: LookupIterator_State = 2;
    /// The next lookup requires an access check -- we can continue iteration on
    /// a successful check, otherwise we should abort.
    pub const ACCESS_CHECK: LookupIterator_State = 3;
    /// Interceptors are API-level hooks for optionally handling a lookup in
    /// embedder code -- if their handling returns false, then we should continue
    /// the iteration, though we should be conscious that an interceptor may have
    /// side effects despite returning false and might invalidate the lookup
    /// iterator state.
    pub const INTERCEPTOR: LookupIterator_State = 4;
    /// Proxies are user-space hooks for handling lookups in JS code.
    /// https://tc39.es/ecma262/#proxy-exotic-object
    pub const JSPROXY: LookupIterator_State = 5;
    /// Accessors are hooks for property getters/setters -- these can be
    /// user-space accessors (AccessorPair), or API accessors (AccessorInfo).
    pub const ACCESSOR: LookupIterator_State = 6;
    /// Data properties are stored as data fields on an object (either properties
    /// or elements).
    pub const DATA: LookupIterator_State = 7;
    /// WasmGC objects are opaque in JS, and appear to have no properties.
    pub const WASM_OBJECT: LookupIterator_State = 8;
    /// The property is being accessed to a deferred module namespace and we need
    /// to trigger evaluation of this module in some accesses.
    pub const MODULE_NAMESPACE: LookupIterator_State = 9;
    /// A LookupIterator in the transition state is in the middle of performing
    /// a data transition (that is, as part of a data property write, updating
    /// the receiver and its map to allow the write).
    ///
    /// This state is not expected to be observed while performing a lookup.
    pub const TRANSITION: LookupIterator_State = 10;
    /// Set state_ to BEFORE_PROPERTY to ensure that the next lookup will be a
    /// PROPERTY lookup.
    pub const BEFORE_PROPERTY: LookupIterator_State = Self::INTERCEPTOR;

    #[inline]
    pub unsafe fn Restart(this: *mut Self) {
        let state = lookup_iterator_interceptor_state::kUninitialized;
        if Self::IsElement(this) {
            Self::RestartInternal_1(this, state);
        } else {
            Self::RestartInternal_0(this, state);
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn state(this: *const Self) -> LookupIterator_State { (*this).state_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { (*this).index_ }

    #[inline]
    pub unsafe fn array_index(this: *const Self) -> u32 { (*this).index_ as u32 }

    /// Returns true if this LookupIterator has an index in the range
    /// [0, size_t::max).
    #[inline]
    pub unsafe fn IsElement(this: *const Self) -> bool { (*this).index_ != Self::kInvalidIndex }

    #[inline]
    pub unsafe fn IsFound(this: *const Self) -> bool { (*this).state_ != Self::NOT_FOUND }

    #[inline]
    pub unsafe fn NotFound(this: *mut Self) {
        (*this).has_property_ = false;
        (*this).state_ = Self::NOT_FOUND;
    }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline]
    pub unsafe fn GetReceiver(this: *const Self) -> DirectHandle<JSAny> { (*this).receiver_ }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> DirectHandle<JSAny> { (*this).lookup_start_object_ }

    #[inline]
    pub unsafe fn check_prototype_chain(this: *const Self) -> bool {
        ((*this).configuration_ & Self::kPrototypeChain) != 0
    }

    #[inline]
    pub unsafe fn property_details(this: *const Self) -> PropertyDetails { (*this).property_details_ }

    #[inline]
    pub unsafe fn property_attributes(this: *const Self) -> PropertyAttributes {
        Self::property_details(this).attributes()
    }

    #[inline]
    pub unsafe fn IsConfigurable(this: *const Self) -> bool { Self::property_details(this).IsConfigurable() }

    #[inline]
    pub unsafe fn IsReadOnly(this: *const Self) -> bool { Self::property_details(this).IsReadOnly() }

    #[inline]
    pub unsafe fn IsEnumerable(this: *const Self) -> bool { Self::property_details(this).IsEnumerable() }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> Representation { Self::property_details(this).representation() }

    #[inline]
    pub unsafe fn constness(this: *const Self) -> PropertyConstness { Self::property_details(this).constness() }

    pub const kInvalidIndex: usize = usize::MAX;

    #[inline]
    pub unsafe fn AssumeValidIndex(this: *mut Self, index: usize) -> usize { index }
}

pub type LookupIterator_InterceptorState = i32;
pub mod lookup_iterator_interceptor_state {
    pub const kUninitialized: i32 = 0;
    pub const kSkipNonMasking: i32 = 1;
    pub const kSkipNonMaskingOwnProperty: i32 = 2;
    pub const kProcessNonMasking: i32 = 3;
}

impl LookupIterator {
    #[inline]
    pub unsafe fn is_js_array_element(this: *const Self, is_element: bool) -> bool {
        is_element && (*this).index_ <= JSArray::kMaxArrayIndex as usize
    }

    #[inline]
    pub unsafe fn LookupInHolder_0(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        if IsSpecialReceiverMap(map) {
            Self::LookupInSpecialHolder_0(this, map, holder)
        } else {
            Self::LookupInRegularHolder_0(this, map, holder)
        }
    }

    #[inline]
    pub unsafe fn LookupInHolder_1(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map>,
        holder: internal_Tagged_c3d49<JSReceiver>,
    ) -> LookupIterator_State {
        if IsSpecialReceiverMap(map) {
            Self::LookupInSpecialHolder_1(this, map, holder)
        } else {
            Self::LookupInRegularHolder_1(this, map, holder)
        }
    }

    #[inline]
    pub unsafe fn RestartLookupForNonMaskingInterceptors_0(this: *mut Self) {
        Self::RestartInternal_0(this, lookup_iterator_interceptor_state::kProcessNonMasking);
    }

    #[inline]
    pub unsafe fn RestartLookupForNonMaskingInterceptors_1(this: *mut Self) {
        Self::RestartInternal_1(this, lookup_iterator_interceptor_state::kProcessNonMasking);
    }

    #[inline]
    pub unsafe fn check_interceptor(this: *const Self) -> bool { ((*this).configuration_ & Self::kInterceptor) != 0 }
}

/// Similar to the LookupIterator, but for concurrent accesses from a background
/// thread.
///
/// Note: This is a work in progress, intended to bundle code related to
/// concurrent lookups here. In its current state, the class is obviously not an
/// 'iterator'. Still, keeping the name for now, with the intent to clarify
/// names and implementation once we've gotten some experience with more
/// involved logic.
/// TODO(jgruber, v8:7790): Consider using a LookupIterator-style interface.
/// TODO(jgruber, v8:7790): Consider merging back into the LookupIterator once
/// functionality and constraints are better known.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentLookupIterator {
    pub _empty: u8,
}

/// Tri-state to distinguish between 'not-present' and 'who-knows' failures.
pub type ConcurrentLookupIterator_Result_ = u32;
impl ConcurrentLookupIterator {
    /// The value was found.
    pub const kPresent: ConcurrentLookupIterator_Result_ = 0;
    /// No value exists.
    pub const kNotPresent: ConcurrentLookupIterator_Result_ = 1;
    /// The operation can't be completed.
    pub const kGaveUp: ConcurrentLookupIterator_Result_ = 2;
}

pub type ConcurrentLookupIterator_SearchCachedProperty = i32;
pub mod concurrent_lookup_iterator_search_cached_property {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

const HASH: usize = core::mem::offset_of!(Name, raw_hash_field_);

const STRING_LENGTH: usize = core::mem::offset_of!(String_, length_);

const SYMBOL_FLAGS: usize = core::mem::offset_of!(Symbol, flags_);

const ARRAY_LENGTH: usize = core::mem::offset_of!(JSArray, length_);

const CAPACITY: usize = FIRST + 4 * HashTableBase::kCapacityIndex as usize;

const KEYS: usize =
    FIRST + 4 * HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd as usize;

/// Below them is a name's type and whether its hash is an index.
const HASH_SHIFT: u32 = 2;

/// Of a symbol's flags: a private symbol, name, method or brand.
const PRIVATE_SYMBOL: u32 = 3;

const kChecked_d8acd: () = assert!(
    core::mem::offset_of!(LookupIterator, has_property_) == core::mem::offset_of!(LookupIterator, state_) + 4
        && core::mem::offset_of!(LookupIterator, interceptor_state_)
            == core::mem::offset_of!(LookupIterator, state_) + 8
);

const kChecked_791fb: () = assert!(LookupIterator::ACCESSOR as u32 + 1 == LookupIterator::DATA as u32);

const kChecked_8c498: () = assert!(
    HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 == 3
        && kHoleNanInt64 as u32 == (kHoleNanInt64 >> 32) as u32
);

const kChecked_4ef93: () = assert!(
    HOLEY_SMI_ELEMENTS as u32
        & HOLEY_ELEMENTS as u32
        & HOLEY_DOUBLE_ELEMENTS as u32
        & HOLEY_NONEXTENSIBLE_ELEMENTS as u32
        & HOLEY_SEALED_ELEMENTS as u32
        & HOLEY_FROZEN_ELEMENTS as u32
        & 1
        == 1
);

/// The end of a walk, and what `finish` writes for it.
#[derive(Clone, Copy)]
struct Walk {
    /// `state_` and above it `has_property_`, or CPP.
    state: u64,
    holder: usize,
    number: usize,
    details: u32,
}

/// C++ has to look.
const CPP: Walk = Walk { state: u64::MAX, holder: 0, number: 0, details: 0 };

/// `holder` has it.
#[inline(always)]
fn found(holder: usize, number: usize, details: u32) -> Walk {
    // An accessor's kind is 1, and its state is the one below that of data.
    Walk { state: (1 << 32 | LookupIterator::DATA as u64).wrapping_sub((details & 1) as u64), holder, number, details }
}

/// Nobody has it, and `holder` was the last one.
#[inline(always)]
fn nobody(holder: usize) -> Walk {
    Walk { state: LookupIterator::NOT_FOUND as u64, holder, number: usize::MAX, details: 0 }
}

/// Detached ones have a type of their own.
#[inline(always)]
fn is_typed_array(kind: u32) -> bool {
    kind.wrapping_sub(instance_types::FIRST_JS_TYPED_ARRAY_TYPE as u32)
        <= instance_types::LAST_JS_TYPED_ARRAY_TYPE as u32 - instance_types::FIRST_JS_TYPED_ARRAY_TYPE as u32
}

/// The way of a name that is unique. `start` is a JSReceiver with this map, whose type is `kind`.
#[inline(always)]
unsafe fn walk_with_name(
    this: *mut LookupIterator,
    start: usize,
    name: usize,
    prototypes: bool,
    map: usize,
    kind: u32,
) -> Walk {
    let cage = start & CAGE;
    let key = name as u32;
    let (mut holder, mut map, mut kind) = (start, map, kind);
    loop {
        if kind <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32 {
            return CPP;
        }
        let bits = word(map, BIT_FIELD_3);
        if bits & IS_DICTIONARY_MAP == 0 {
            let count = (bits >> DESCRIPTORS_SHIFT & DESCRIPTORS_MASK) as usize;
            if count != 0 {
                let entries = cage.wrapping_add(word(map, DESCRIPTORS) as usize).wrapping_add(ENTRIES - TAG);
                let mut number;
                if count <= 8 && entries & 4095 <= 4096 - 8 * ENTRY {
                    number = search(entries, count, key);
                } else {
                    // `DescriptorArray::SearchWithCache`
                    let cache = Isolate::descriptor_lookup_cache(rt::Pointer::address((*this).isolate_));
                    let (source, unique) = (
                        rt::bit_cast::<usize, internal_Tagged_c3d49<Map>>(map),
                        rt::bit_cast::<usize, internal_Tagged_c3d49<Name>>(name),
                    );
                    let cached = DescriptorLookupCache::Lookup(cache, source, unique);
                    // kNotFound is a very large number then.
                    number = cached as u32 as usize;
                    if cached == DescriptorLookupCache::kAbsent {
                        if !can_search(entries, count) {
                            return CPP;
                        }
                        number = search(entries, count, key);
                        DescriptorLookupCache::Update(
                            cache,
                            source,
                            unique,
                            if number < count { number as i32 } else { DescriptorArray::kNotFound },
                        );
                    }
                }
                if number < count {
                    let details =
                        *(entries.wrapping_add(ENTRY.wrapping_mul(number)).wrapping_add(4) as *const i32) >> 1;
                    return found(holder, number, details as u32);
                }
            }
        } else {
            let properties = word(holder, PROPERTIES);
            // A Smi is a hash, and there are no properties.
            if properties & TAG as u32 != 0 {
                let dictionary = cage.wrapping_add(properties as usize);
                let mask = (word(dictionary, CAPACITY) >> 1).wrapping_sub(1);
                let mut number = word(name, HASH) >> HASH_SHIFT & mask;
                let mut step: u32 = 1;
                loop {
                    let entry = dictionary.wrapping_add(KEYS - TAG).wrapping_add(ENTRY.wrapping_mul(number as usize));
                    let there = *(entry as *const u32);
                    if there == key {
                        let details = *(entry.wrapping_add(8) as *const i32) >> 1;
                        return found(holder, number as usize, details as u32);
                    }
                    if there == crate::static_roots::UndefinedValue {
                        break;
                    }
                    number = number.wrapping_add(step) & mask;
                    step = step.wrapping_add(1);
                }
            }
        }
        // `LookupIterator::NotFound`: the name may be a number that isn't an index.
        if is_typed_array(kind)
            && word(cage.wrapping_add(word(name, 0) as usize), TYPE_AND_BITS) & 0xffff
                < instance_types::FIRST_NONSTRING_TYPE as u32
        {
            return CPP;
        }
        let next = word(map, PROTOTYPE);
        if !prototypes || next == crate::static_roots::NullValue {
            return nobody(holder);
        }
        holder = cage.wrapping_add(next as usize);
        map = cage.wrapping_add(word(holder, 0) as usize);
        kind = word(map, TYPE_AND_BITS) & 0xffff;
    }
}

/// The way of an index that isn't above JSObject::kMaxElementIndex. `bits` are the map's from its type on.
#[inline(always)]
unsafe fn walk_with_index(start: usize, index: usize, prototypes: bool, map: usize, bits: u32) -> Walk {
    let cage = start & CAGE;
    let (mut holder, mut map, mut bits) = (start, map, bits);
    let starts_with_array = bits & 0xffff == instance_types::JS_ARRAY_TYPE as u32;
    loop {
        let kind = bits >> KIND_SHIFT;
        if bits & 0xffff <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32 || kind > HOLEY_FROZEN_ELEMENTS as u32 {
            return CPP;
        }
        let elements = cage.wrapping_add(word(holder, ELEMENTS) as usize);
        let length = if bits & 0xffff == instance_types::JS_ARRAY_TYPE as u32 {
            word(holder, ARRAY_LENGTH) >> 1
        } else {
            word(elements, LENGTH)
        };
        if index < length as usize {
            let first = elements.wrapping_add(FIRST - TAG);
            let is_hole = if kind & 1 == 0 {
                false
            } else if kind == HOLEY_DOUBLE_ELEMENTS as u32 {
                *(first.wrapping_add(index.wrapping_mul(8)) as *const u64) == kHoleNanInt64 as u64
            } else {
                *(first.wrapping_add(index.wrapping_mul(4)) as *const u32) == crate::static_roots::TheHoleValue
            };
            if !is_hole {
                if starts_with_array && holder != start {
                    // It counts these.
                    return CPP;
                }
                let mut details = PropertyDetails::Empty(property_cell_type::kNoCell);
                if kind >= PACKED_SEALED_ELEMENTS as u32 {
                    details =
                        details.CopyAddAttributes(if kind >= PACKED_FROZEN_ELEMENTS as u32 { FROZEN } else { SEALED });
                }
                return found(holder, index, rt::bit_cast::<PropertyDetails, u32>(details));
            }
        }
        let next = word(map, PROTOTYPE);
        if !prototypes || next == crate::static_roots::NullValue {
            return nobody(holder);
        }
        holder = cage.wrapping_add(next as usize);
        map = cage.wrapping_add(word(holder, 0) as usize);
        bits = word(map, TYPE_AND_BITS);
    }
}

/// What the constructor's arguments say.
#[inline(always)]
unsafe fn begin(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny>,
    name: DirectHandle<Name>,
    index: usize,
    start: DirectHandle<JSAny>,
    configuration: LookupIterator_Configuration,
) {
    (*this).configuration_ = configuration;
    (*this).interceptor_state_ = lookup_iterator_interceptor_state::kUninitialized;
    (*this).isolate_ = isolate.into();
    (*this).name_ = name;
    (*this).transition_ = core::mem::zeroed();
    (*this).receiver_ = receiver;
    (*this).lookup_start_object_ = start;
    (*this).index_ = index;
}

/// What a walk has found.
#[inline(always)]
unsafe fn end(this: *mut LookupIterator, state: u64, details: u32, number: usize, holder: DirectHandle<JSReceiver>) {
    ((&raw mut (*this).state_) as *mut u64).write_unaligned(state);
    (*this).property_details_ = rt::bit_cast::<u32, PropertyDetails>(details);
    (*this).number_ = rt::bit_cast::<usize, InternalIndex>(number);
    (*this).holder_ = holder;
}

/// Nothing is found, and no holder known: so `Start` wants it.
#[inline(always)]
unsafe fn empty(this: *mut LookupIterator, state: u64) { end(this, state, 0, usize::MAX, core::mem::zeroed()); }

const STRING_START: u64 = 1 << 32 | LookupIterator::STRING_LOOKUP_START_OBJECT as u64;

const NOTHING: u64 = LookupIterator::NOT_FOUND as u64;

#[inline(always)]
unsafe fn finish(this: *mut LookupIterator, walk: Walk) {
    // The object from which the lookup starts has a handle already.
    let mut holder = rt::bit_cast::<DirectHandle<JSAny>, DirectHandle<JSReceiver>>((*this).lookup_start_object_);
    if walk.holder != object_of(holder) {
        holder = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
            rt::bit_cast::<usize, internal_Tagged_c3d49<JSReceiver>>(walk.holder),
            rt::Pointer::address((*this).isolate_),
        );
    }
    end(this, walk.state, walk.details, walk.number, holder);
    compare_with_cpp(this);
}

/// The lookup of `name_`, whose name is `name`.
#[inline(always)]
unsafe fn look_up_name(this: *mut LookupIterator, name: usize) {
    let start = object_of((*this).lookup_start_object_);
    let prototypes = (*this).configuration_ as u32 & LookupIterator::kPrototypeChain as u32 != 0;
    let (mut holder, mut map, mut kind) = (start, 0, 0);
    if start & TAG != 0 {
        map = object_at(start, 0);
        kind = word(map, TYPE_AND_BITS) & 0xffff;
    }
    if kind < instance_types::FIRST_JS_RECEIVER_TYPE as u32 {
        // Strings are the only non-JSReceiver objects with properties (only elements and 'length') directly on the wrapper.
        if kind < instance_types::FIRST_NONSTRING_TYPE as u32
            && start & TAG != 0
            && name as u32 == crate::static_roots::length_string
        {
            return empty(this, STRING_START);
        }
        if !prototypes {
            return empty(this, NOTHING);
        }
        holder =
            rt::bit_cast::<internal_Tagged_c3d49<JSReceiver>, usize>(LookupIterator::GetRootForNonJSReceiver(this));
        map = object_at(holder, 0);
        kind = word(map, TYPE_AND_BITS) & 0xffff;
    }
    let walk = walk_with_name(this, holder, name, prototypes, map, kind);
    if walk.state != CPP.state {
        return finish(this, walk);
    }
    empty(this, NOTHING);
    LookupIterator::Start_0(this);
}

/// The same for `index_`.
#[inline(always)]
unsafe fn look_up_index(this: *mut LookupIterator, index: usize) {
    let start = object_of((*this).lookup_start_object_);
    if start & TAG != 0 && index <= JSObject::kMaxElementIndex as usize {
        let map = object_at(start, 0);
        let bits = word(map, TYPE_AND_BITS);
        if bits & 0xffff >= instance_types::FIRST_JS_RECEIVER_TYPE as u32 {
            let walk = walk_with_index(
                start,
                index,
                (*this).configuration_ as u32 & LookupIterator::kPrototypeChain as u32 != 0,
                map,
                bits,
            );
            if walk.state != CPP.state {
                return finish(this, walk);
            }
        } else if bits & 0xffff < instance_types::FIRST_NONSTRING_TYPE as u32
            && index < word(start, STRING_LENGTH) as usize
        {
            return empty(this, STRING_START);
        }
    }
    empty(this, NOTHING);
    LookupIterator::Start_1(this);
}

#[inline(always)]
unsafe fn compare_with_cpp(_this: *mut LookupIterator) {}

#[inline(never)]
unsafe fn with_name(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny>,
    name: DirectHandle<Name>,
    start_handle: DirectHandle<JSAny>,
    configuration: LookupIterator_Configuration,
) {
    let (mut name, mut configuration) = (name, configuration);
    let mut key = object_of(name);
    let kind = word(object_at(key, 0), TYPE_AND_BITS) & 0xffff;
    if kind >= kNotInternalizedTag {
        if kind < instance_types::FIRST_NONSTRING_TYPE as u32 {
            // `Factory::InternalizeName`
            name = rt::bit_cast(StringTable::LookupString(Isolate::string_table(isolate), isolate, rt::bit_cast(name)));
            key = object_of(name);
        } else if word(key, SYMBOL_FLAGS) & PRIVATE_SYMBOL != 0 {
            // `ComputeConfiguration`
            configuration = LookupIterator::OWN_SKIP_INTERCEPTOR;
        }
    }
    begin(this, isolate, receiver, name, LookupIterator::kInvalidIndex, start_handle, configuration);
    look_up_name(this, key);
}

#[inline(never)]
unsafe fn with_index(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny>,
    name: DirectHandle<Name>,
    index: usize,
    start_handle: DirectHandle<JSAny>,
    configuration: LookupIterator_Configuration,
) {
    // Maintain the invariant that if name_ is present, it is internalized.
    let name = if !name.is_null() && type_of_name(name) >= kNotInternalizedTag { core::mem::zeroed() } else { name };
    begin(this, isolate, receiver, name, index, start_handle, configuration);
    look_up_index(this, index);
}

#[inline(always)]
unsafe fn type_of_name(name: DirectHandle<Name>) -> u32 { word(object_at(object_of(name), 0), TYPE_AND_BITS) & 0xffff }

/// An index that only typed arrays and arrays of WebAssembly can have. For all others it is a name.
#[cold]
#[inline(never)]
unsafe fn with_large_index(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny>,
    name: DirectHandle<Name>,
    index: usize,
    start_handle: DirectHandle<JSAny>,
    configuration: LookupIterator_Configuration,
) {
    let start = object_of(start_handle);
    let mut kind = 0;
    if start & TAG != 0 {
        kind = word(object_at(start, 0), TYPE_AND_BITS) & 0xffff;
    }
    let mut name = name;
    if !is_typed_array(kind) && kind != instance_types::WASM_ARRAY_TYPE as u32 {
        // We will need the key represented as an internalized string.
        if name.is_null() {
            name = rt::bit_cast(Factory::SizeToString(Isolate::factory(isolate), index, true));
        }
        if type_of_name(name) & (kIsNotStringMask | kIsNotInternalizedMask) == kNotInternalizedTag {
            name = rt::bit_cast(StringTable::LookupString(Isolate::string_table(isolate), isolate, rt::bit_cast(name)));
        }
    } else if !name.is_null() && type_of_name(name) >= kNotInternalizedTag {
        name = core::mem::zeroed();
    }
    begin(this, isolate, receiver, name, index, start_handle, configuration);
    empty(this, NOTHING);
    LookupIterator::Start_1(this);
}

/// `FetchValue`. That of C++ does what needs a call or memory: numbers in fields of doubles, elements in dictionaries and typed arrays, the global object.
#[inline(always)]
unsafe fn fetch(
    this: *const LookupIterator,
    allow_allocation: StrongAlias<AllowAllocationTag, bool>,
) -> DirectHandle<Object> {
    let holder = object_of((*this).holder_);
    let map = object_at(holder, 0);
    let number = (*this).number_.raw_value();
    let value;
    if (*this).index_ != LookupIterator::kInvalidIndex {
        let kind = word(map, TYPE_AND_BITS) >> KIND_SHIFT;
        if (*this).index_ > JSObject::kMaxElementIndex as usize
            || kind > HOLEY_FROZEN_ELEMENTS as u32
            || kind & !1 == PACKED_DOUBLE_ELEMENTS as u32
        {
            return LookupIterator::FetchValue(this, allow_allocation);
        }
        value = word(object_at(holder, ELEMENTS), FIRST.wrapping_add(number.wrapping_mul(4)));
    } else if word(map, BIT_FIELD_3) & IS_DICTIONARY_MAP == 0 {
        let details = (*this).property_details_;
        if details.location() == property_location::kField {
            if details.representation().IsDouble() {
                return LookupIterator::FetchValue(this, allow_allocation);
            }
            let storage = if details.is_in_object() { holder } else { object_at(holder, PROPERTIES) };
            value = word(storage, (details.field_offset() as usize).wrapping_mul(4));
        } else {
            value = word(object_at(map, DESCRIPTORS), (ENTRIES + 8).wrapping_add(ENTRY.wrapping_mul(number)));
        }
    } else {
        if word(map, TYPE_AND_BITS) & 0xffff == instance_types::JS_GLOBAL_OBJECT_TYPE as u32 {
            return LookupIterator::FetchValue(this, allow_allocation);
        }
        value = word(object_at(holder, PROPERTIES), (KEYS + 4).wrapping_add(ENTRY.wrapping_mul(number)));
    }
    DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        rt::bit_cast::<usize, Tagged_Object>((holder & CAGE).wrapping_add(value as usize)),
        rt::Pointer::address((*this).isolate_),
    )
}
