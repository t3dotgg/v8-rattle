// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-inl.h, src/objects/lookup.cc, src/objects/lookup.h

use crate::include::v8_maybe::{Just_ShouldThrow, Just_bool_148, Maybe_ShouldThrow, Maybe_bool, Nothing_bool, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::common::assert_scope::AllowJSObjectModification;
use crate::src::common::globals::{
    ShouldThrow, StoreOrigin, allocation_type, kAcquireLoad, kRelaxedLoad, kRelaxedStore, kReleaseStore, store_origin,
};
use crate::src::copies::base::logging::{
    CmpEQImpl_Tagged_Map_ref_d225, CmpEQImpl_Tagged_Object_ref_Tagged_Map_ref,
    base_CmpEQImpl_State_State_State_State_424_ec6b3,
};
use crate::src::copies::lib::__optional::optional::{
    optional_Tagged_Name, optional_Tagged_Object, optional_Tagged_PropertyCell,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessorPair, DirectHandle_FixedArrayBase, DirectHandle_GlobalDictionary,
    DirectHandle_InterceptorInfo, DirectHandle_JSAny, DirectHandle_JSDeferredModuleNamespace,
    DirectHandle_JSGlobalObject, DirectHandle_JSModuleNamespace, DirectHandle_JSObject, DirectHandle_JSProxy,
    DirectHandle_JSReceiver, DirectHandle_JSTypedArray, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NameDictionary, DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_PropertyCell,
    DirectHandle_PrototypeInfo, DirectHandle_Symbol, DirectHandle_Union_JSObject_JSProxy,
    DirectHandle_Union_Map_PropertyCell, DirectHandle_Union_Smi_Cell, Handle_Map, Handle_Name, Handle_Object,
    Handle_String_, direct_handle_InterceptorInfo, direct_handle_JSGlobalObject, direct_handle_JSReceiver,
    direct_handle_Map, direct_handle_Name, direct_handle_Name_LocalIsolate_ptr, direct_handle_Object,
    direct_handle_PropertyCell, handle_Smi, indirect_handle_Object_Isolate_ptr,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::numbers::conversions::IsSpecialIndex;
use crate::src::objects::api_callbacks::{AccessCheckInfo, GetHolderForApi, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    Cast_5106, Cast_9359, Cast_AccessorPair_Object_DirectHandle, Cast_AccessorPair_Object_Tagged,
    Cast_FixedArray_FixedArrayBase_Tagged, Cast_HeapObject_JSAny_DirectHandle, Cast_InterceptorInfo_Object_Tagged,
    Cast_JSGlobalObject_3f8b, Cast_JSGlobalObject_8b6f, Cast_JSGlobalObject_HeapObject_Tagged,
    Cast_JSGlobalObject_JSObject_Tagged, Cast_JSGlobalObject_JSReceiver_Tagged, Cast_JSGlobalProxy_JSAny_DirectHandle,
    Cast_JSGlobalProxy_JSAny_Tagged, Cast_JSObject_JSAny_DirectHandle, Cast_JSObject_JSObject_Tagged,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_JSObject_JSReceiver_Tagged, Cast_JSObject_d6f1,
    Cast_JSProxy_JSReceiver_DirectHandle, Cast_JSReceiver_335f, Cast_JSReceiver_79a3,
    Cast_JSReceiver_HeapObject_Tagged, Cast_JSReceiver_JSAny_DirectHandle, Cast_JSReceiver_JSPrototype_Tagged,
    Cast_JSTypedArray_a076, Cast_Map_6982, Cast_Name_Object_DirectHandle, Cast_Name_Object_Handle,
    Cast_Object_JSAny_DirectHandle, Cast_Object_JSReceiver_DirectHandle, Cast_Object_Object_DirectHandle,
    Cast_Object_Object_Handle, Cast_Object_String__Handle, Cast_PropertyCell_1188, Cast_String__JSAny_DirectHandle,
    Cast_String__JSAny_Tagged, Cast_String__Name_Tagged, Cast_ba99, Cast_d283, Cast_f455,
    TryCast_AccessorPair_Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary_GlobalDictionary_1cb1, BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6,
    GlobalDictionary, NameDictionary, NumberDictionary,
};
use crate::src::objects::elements::ElementsAccessor_vtable;
use crate::src::objects::elements_kind::{
    ElementsKind, GetHoleyElementsKind, GetMoreGeneralElementsKind, IsDictionaryElementsKind, IsFrozenElementsKind,
    IsHoleyElementsKind, IsHoleyElementsKindForRead, IsNonextensibleElementsKind, IsSealedElementsKind,
    IsSmiOrObjectElementsKind, IsStringWrapperElementsKind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsFixedArray_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject,
    IsJSArrayConstructor, IsJSArrayIterator, IsJSArrayIteratorPrototype, IsJSArray_Tagged_HeapObject, IsJSFunction,
    IsJSGlobalObject_Tagged_HeapObject, IsJSGlobalProxy, IsJSIteratorPrototype, IsJSMapIteratorPrototype,
    IsJSMapIterator_Tagged_HeapObject, IsJSObject, IsJSObjectPrototype, IsJSObject_Tagged_HeapObject,
    IsJSPrimitiveWrapper_Tagged_HeapObject, IsJSPromiseConstructor, IsJSPromisePrototype,
    IsJSPromise_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject, IsJSReceiver, IsJSRegExpConstructor,
    IsJSRegExpPrototype, IsJSRegExp_Tagged_HeapObject, IsJSSetIteratorPrototype, IsJSSetIterator_Tagged_HeapObject,
    IsJSSetPrototype, IsJSSet_Tagged_HeapObject, IsJSStringIterator, IsJSStringIteratorPrototype, IsJSTypedArray,
    IsJSTypedArrayPrototype, IsJSTypedArray_Tagged_HeapObject, IsMap, IsNumberDictionary_Tagged_HeapObject,
    IsPropertyCell_Tagged_HeapObject, IsString, IsString_Tagged_HeapObject, IsSymbol_Tagged_HeapObject,
    IsTypedArrayConstructor, IsUninitializedHeapNumber, IsWasmArray, IsWasmObject_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    IsAnyWasmObjectMap, IsInternalizedString_InstanceType, IsJSArrayMap, IsJSGlobalObjectMap, IsJSGlobalProxyMap,
    IsJSModuleNamespaceMap, IsJSProxyMap, IsMaybeReadOnlyJSObjectMap, IsThinString_InstanceType,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, IsSpecialReceiverMap, IsStringWrapper_Tagged_HeapObject, KEEP_INOBJECT_PROPERTIES,
    Object, PropertyNormalizationMode, UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball_predicates::{IsNull_Tagged_HeapObject, IsPropertyCellHole, IsUninitializedHole};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    DONT_ENUM, FROZEN, PropertyAttributes, PropertyConstness, PropertyDetails, READ_ONLY, Representation, SEALED,
    property_cell_type, property_constness, property_kind, property_location,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged_3308, Tagged_803d, Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_InterceptorInfo, Tagged_JSObject,
    Tagged_JSReceiver, Tagged_Map, Tagged_Name, Tagged_Object, Tagged_String_, Tagged_Union_Smi_Hole,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::unicode::Latin1;

impl LookupIterator {
    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle_JSAny,
        name: DirectHandle_Name,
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
        receiver: DirectHandle_JSAny,
        name: DirectHandle_Name,
        lookup_start_object: DirectHandle_JSAny,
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
        receiver: DirectHandle_JSAny,
        index: usize,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            DirectHandle_Name::new(),
            Self::AssumeValidIndex(this, index),
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn ctor_DirectHandle_JSAny(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle_JSAny,
        index: usize,
        lookup_start_object: DirectHandle_JSAny,
        configuration: LookupIterator_Configuration,
    ) {
        Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
            this,
            isolate,
            receiver,
            DirectHandle_Name::new(),
            Self::AssumeValidIndex(this, index),
            lookup_start_object,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle_JSAny,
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
        receiver: DirectHandle_JSAny,
        key: PropertyKey,
        lookup_start_object: DirectHandle_JSAny,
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
    #[inline]
    pub unsafe fn internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8367e(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle_JSAny,
        name: DirectHandle_Name,
        index: usize,
        lookup_start_object: DirectHandle_JSAny,
        configuration: LookupIterator_Configuration,
    ) {
        (*this).configuration_ = Self::ComputeConfiguration(isolate, configuration, index, name);
        (*this).state_ = Self::NOT_FOUND;
        (*this).has_property_ = false;
        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kUninitialized;
        (*this).property_details_ = PropertyDetails::Empty(property_cell_type::kNoCell);
        (*this).isolate_ = isolate;
        (*this).name_ = name;
        (*this).transition_ = DirectHandle_Union_Map_PropertyCell::new();
        (*this).receiver_ = receiver;
        (*this).holder_ = DirectHandle_JSReceiver::new();
        (*this).lookup_start_object_ = lookup_start_object;
        (*this).index_ = index;
        (*this).number_ = InternalIndex::NotFound();
        if Self::IsElement(this) {
            // If we're not looking at a TypedArray, we will need the key represented
            // as an internalized string.
            if (*this).index_ > JSObject::kMaxElementIndex as usize
                && !IsJSTypedArray(lookup_start_object.op_deref().base)
                && !IsWasmArray(lookup_start_object.op_deref().base)
            {
                if (*this).name_.is_null() {
                    (*this).name_ = DirectHandle_Name::new_String_(Factory::SizeToString(
                        Isolate::factory(isolate),
                        (*this).index_,
                        true,
                    ));
                }
                (*this).name_ =
                    Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
            } else if !(*this).name_.is_null() && !IsInternalizedString_Tagged_HeapObject((*this).name_.op_deref().base)
            {
                // Maintain the invariant that if name_ is present, it is internalized.
                (*this).name_ = DirectHandle_Name::new();
            }
            Self::Start_1(this);
        } else {
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
            Self::Start_0(this);
        }
    }
}

impl PropertyKey {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, index: f64) -> Self {
        Self { name_: DirectHandle_Name::new(), index_: rt::f64_to_usize(index) }
    }

    #[inline]
    pub unsafe fn new_DirectHandle(isolate: *mut Isolate, name: DirectHandle_Name, index: usize) -> Self {
        Self { name_: name, index_: index }
    }

    #[inline]
    pub unsafe fn ctor_DirectHandle(this: *mut Self, isolate: *mut Isolate, name: DirectHandle_Name) {
        (*this).name_ = DirectHandle_Name::new();
        if Name::AsIntegerIndex(name.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).name_ = name;
        } else {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), name);
        }
    }

    #[inline]
    pub unsafe fn ctor_Handle(this: *mut Self, isolate: *mut Isolate, name: Handle_Name) {
        (*this).name_ = DirectHandle_Name::new();
        if Name::AsIntegerIndex(name.op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).name_ = DirectHandle_Name::new_Name(name);
        } else {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = DirectHandle_Name::new_Name(Factory::InternalizeName_Name(Isolate::factory(isolate), name));
        }
    }

    #[inline]
    pub unsafe fn ctor_Object_DirectHandle(this: *mut Self, isolate: *mut Isolate, valid_key: DirectHandle_Object) {
        (*this).name_ = DirectHandle_Name::new();
        let mut valid_obj = Cast_Object_Object_DirectHandle(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.op_deref(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.op_deref()) {
            // Negative or out of range -> treat as named property.
            valid_obj = DirectHandle_Object::new_String_(FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                valid_obj,
                number_cache_mode::kBoth,
            ));
        }
        (*this).name_ = Cast_Name_Object_DirectHandle(valid_obj, SourceLocation::CurrentIfDebug());
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }

    #[inline]
    pub unsafe fn ctor_Object_Handle(this: *mut Self, isolate: *mut Isolate, valid_key: Handle_Object) {
        (*this).name_ = DirectHandle_Name::new();
        let mut valid_obj = Cast_Object_Object_Handle(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.op_deref(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.op_deref()) {
            // Negative or out of range -> treat as named property.
            valid_obj = Handle_Object::new_String_(FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                DirectHandle_Object::new_Object(valid_obj),
                number_cache_mode::kBoth,
            ));
        }
        (*this).name_ =
            DirectHandle_Name::new_Name(Cast_Name_Object_Handle(valid_obj, SourceLocation::CurrentIfDebug()));
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }

    #[inline]
    pub unsafe fn ctor_String__Handle(this: *mut Self, isolate: *mut Isolate, valid_key: Handle_String_) {
        (*this).name_ = DirectHandle_Name::new();
        let mut valid_obj = Cast_Object_String__Handle(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.op_deref(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.op_deref()) {
            // Negative or out of range -> treat as named property.
            valid_obj = Handle_Object::new_String_(FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                DirectHandle_Object::new_Object(valid_obj),
                number_cache_mode::kBoth,
            ));
        }
        (*this).name_ =
            DirectHandle_Name::new_Name(Cast_Name_Object_Handle(valid_obj, SourceLocation::CurrentIfDebug()));
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }

    #[inline]
    pub unsafe fn ctor_JSAny_DirectHandle(this: *mut Self, isolate: *mut Isolate, valid_key: DirectHandle_JSAny) {
        (*this).name_ = DirectHandle_Name::new();
        let mut valid_obj = Cast_Object_JSAny_DirectHandle(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.op_deref(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.op_deref()) {
            // Negative or out of range -> treat as named property.
            valid_obj = DirectHandle_Object::new_String_(FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                valid_obj,
                number_cache_mode::kBoth,
            ));
        }
        (*this).name_ = Cast_Name_Object_DirectHandle(valid_obj, SourceLocation::CurrentIfDebug());
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }

    pub unsafe fn ctor_Object_DirectHandle_bool_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle_Object,
        success: *mut bool,
    ) {
        (*this).name_ = DirectHandle_Name::new();
        if Object::ToIntegerIndex(key.op_deref(), &raw mut (*this).index_) {
            *success = true;
            return;
        }
        *success = Object::ToName_DirectHandle(isolate, key).ToHandle_Name(&raw mut (*this).name_);
        if !*success {
            (*this).index_ = LookupIterator::kInvalidIndex;
            return;
        }
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            // Make sure the name is internalized.
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
            // {AsIntegerIndex} may modify {index_} before deciding to fail.
            (*this).index_ = LookupIterator::kInvalidIndex;
        }
    }

    pub unsafe fn ctor_Object_Handle_bool_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        key: Handle_Object,
        success: *mut bool,
    ) {
        (*this).name_ = DirectHandle_Name::new();
        if Object::ToIntegerIndex(key.op_deref(), &raw mut (*this).index_) {
            *success = true;
            return;
        }
        *success = Object::ToName_Handle(isolate, key).ToHandle_Name(&raw mut (*this).name_);
        if !*success {
            (*this).index_ = LookupIterator::kInvalidIndex;
            return;
        }
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            // Make sure the name is internalized.
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
            // {AsIntegerIndex} may modify {index_} before deciding to fail.
            (*this).index_ = LookupIterator::kInvalidIndex;
        }
    }

    #[inline]
    pub unsafe fn is_element(self) -> bool { self.index_ != LookupIterator::kInvalidIndex }

    #[inline]
    pub unsafe fn GetName(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_Name {
        if (*this).name_.is_null() {
            (*this).name_ =
                DirectHandle_Name::new_String_(Factory::SizeToString(Isolate::factory(isolate), (*this).index_, true));
        }
        (*this).name_
    }
}

impl LookupIterator {
    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle_Name { (*this).name_ }

    #[inline]
    pub unsafe fn name_for_transition(this: *const Self) -> DirectHandle_Name { (*this).name_ }

    #[inline]
    pub unsafe fn GetName(this: *mut Self) -> DirectHandle_Name {
        if (*this).name_.is_null() {
            (*this).name_ =
                DirectHandle_Name::new_String_(Factory::SizeToString(Self::factory(this), (*this).index_, true));
        }
        (*this).name_
    }

    #[inline]
    pub unsafe fn GetKey(this: *const Self) -> PropertyKey {
        PropertyKey::new_DirectHandle((*this).isolate_, (*this).name_, (*this).index_)
    }

    #[inline]
    pub unsafe fn IsElement_Tagged_JSReceiver(this: *const Self, object: Tagged_JSReceiver) -> bool {
        (*this).index_ <= JSObject::kMaxElementIndex as usize
            || ((*this).index_ != Self::kInvalidIndex
                && Map::has_any_typed_array_or_wasm_array_elements(
                    HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow(),
                ))
    }

    #[inline]
    pub unsafe fn IsAnyPrivateName(this: *const Self) -> bool {
        !Self::IsElement(this) && Name::IsAnyPrivateName(Self::name(this).op_arrow().op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn is_dictionary_holder(this: *const Self) -> bool {
        !JSReceiver::HasFastProperties((*this).holder_.op_arrow().op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn transition_map(this: *const Self) -> DirectHandle_Map {
        Cast_Map_6982((*this).transition_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn transition_cell(this: *const Self) -> DirectHandle_PropertyCell {
        Cast_PropertyCell_1188((*this).transition_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSDeferredModuleNamespace(this: *const Self) -> DirectHandle_JSDeferredModuleNamespace {
        Cast_9359((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSGlobalObject(this: *const Self) -> DirectHandle_JSGlobalObject {
        Cast_JSGlobalObject_8b6f((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSModuleNamespace(this: *const Self) -> DirectHandle_JSModuleNamespace {
        Cast_5106((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSObject(this: *const Self) -> DirectHandle_JSObject {
        Cast_JSObject_JSReceiver_DirectHandle((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSProxy(this: *const Self) -> DirectHandle_JSProxy {
        Cast_JSProxy_JSReceiver_DirectHandle((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSReceiver(this: *const Self) -> DirectHandle_JSReceiver {
        Cast_JSReceiver_335f((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_JSTypedArray(this: *const Self) -> DirectHandle_JSTypedArray {
        Cast_JSTypedArray_a076((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetHolder_Object(this: *const Self) -> DirectHandle_Object {
        Cast_Object_JSReceiver_DirectHandle((*this).holder_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ExtendingNonExtensible(this: *mut Self, receiver: DirectHandle_JSReceiver) -> bool {
        let receiver_map = HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject);
        if Map::is_extensible(receiver_map.op_arrow()) {
            return false;
        }
        // Extending with elements and non-private properties is not allowed.
        if Self::IsElement(this) || !Name::IsAnyPrivate((*this).name_.op_arrow().op_arrow().op_arrow()) {
            return true;
        }
        rt::check!(!IsMaybeReadOnlyJSObjectMap(receiver_map), V8_Fatal, c"!IsMaybeReadOnlyJSObjectMap(receiver_map)");
        // Wasm objects have a fixed layout and must never transition their map.
        if IsAnyWasmObjectMap(receiver_map) {
            return true;
        }
        // Internal private symbols are engine implementation details and can always
        // be added to non-extensible objects.
        if Name::IsPrivateInternal((*this).name_.op_arrow().op_arrow().op_arrow()) {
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
        if IsPropertyCell_Tagged_HeapObject((*this).transition_.op_deref().base)
            || (Map::is_dictionary_map(Self::transition_map(this).op_arrow().op_arrow().op_arrow())
                && !JSReceiver::HasFastProperties(
                    Self::GetStoreTarget_JSReceiver(this).op_arrow().op_arrow().op_arrow(),
                ))
        {
            return true;
        }
        let back_pointer = Tagged_Object::new_TaggedImpl_1_usize(
            Map::GetBackPointer(Self::transition_map(this).op_arrow().op_arrow().op_arrow()).base,
        );
        if IsMap(back_pointer) {
            let a_2 = HeapObject::map(
                Self::GetStoreTarget_JSReceiver(this).op_arrow().op_arrow().op_arrow() as *const HeapObject
            );
            let _cmp: bool = CmpEQImpl_Tagged_Object_ref_Tagged_Map_ref(back_pointer, a_2);
            rt::check!(_cmp, V8_Fatal, c"back_pointer == GetStoreTarget<JSReceiver>()->map()");
            return true;
        }
        false
    }

    // static
    #[inline]
    pub unsafe fn UpdateProtector_Isolate_ptr(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSAny,
        name: DirectHandle_Name,
        value: MaybeDirectHandle_Object,
        old_value: MaybeDirectHandle_Object,
    ) {
        // This check must be kept in sync with
        // CodeStubAssembler::CheckForAssociatedProtector!
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let maybe_protector: bool = roots.IsNameForProtector(name.op_deref().base);
        if maybe_protector {
            Self::InternalUpdateProtector(isolate, receiver, name, value, old_value);
        }
    }

    #[inline]
    pub unsafe fn UpdateProtector(
        this: *mut Self,
        value: MaybeDirectHandle_Object,
        old_value: MaybeDirectHandle_Object,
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

    // static
    #[inline]
    pub unsafe fn ComputeConfiguration(
        isolate: *mut Isolate,
        configuration: LookupIterator_Configuration,
        index: usize,
        name: DirectHandle_Name,
    ) -> LookupIterator_Configuration {
        if index != Self::kInvalidIndex {
            return configuration;
        }
        if Name::IsAnyPrivate(name.op_arrow().op_arrow().op_arrow()) {
            Self::OWN_SKIP_INTERCEPTOR
        } else {
            configuration
        }
    }

    #[inline]
    pub unsafe fn GetStoreTarget_JSObject(this: *const Self) -> DirectHandle_JSObject {
        if IsJSGlobalProxy((*this).receiver_.op_deref().base) {
            let prototype = Map::prototype(
                HeapObject::map(
                    &raw const (*Cast_JSGlobalProxy_JSAny_Tagged(
                        (*this).receiver_.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow())
                    .base
                    .base
                    .base
                    .base
                    .base,
                )
                .op_arrow(),
            )
            .base;
            if IsJSGlobalObject_Tagged_HeapObject(prototype) {
                return DirectHandle_JSObject::new_JSGlobalObject_DirectHandle_JSGlobalObject(
                    direct_handle_JSGlobalObject(
                        Cast_JSGlobalObject_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug()),
                        (*this).isolate_,
                    ),
                );
            }
        }
        Cast_JSObject_JSAny_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetStoreTarget_JSReceiver(this: *const Self) -> DirectHandle_JSReceiver {
        if IsJSGlobalProxy((*this).receiver_.op_deref().base) {
            let prototype = Map::prototype(
                HeapObject::map(
                    &raw const (*Cast_JSGlobalProxy_JSAny_Tagged(
                        (*this).receiver_.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow())
                    .base
                    .base
                    .base
                    .base
                    .base,
                )
                .op_arrow(),
            )
            .base;
            if IsJSGlobalObject_Tagged_HeapObject(prototype) {
                return DirectHandle_JSReceiver::new_JSGlobalObject_DirectHandle_JSGlobalObject(
                    direct_handle_JSGlobalObject(
                        Cast_JSGlobalObject_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug()),
                        (*this).isolate_,
                    ),
                );
            }
        }
        Cast_JSReceiver_JSAny_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetStoreTarget_Union_JSObject_JSProxy(this: *const Self) -> DirectHandle_Union_JSObject_JSProxy {
        if IsJSGlobalProxy((*this).receiver_.op_deref().base) {
            let prototype = Map::prototype(
                HeapObject::map(
                    &raw const (*Cast_JSGlobalProxy_JSAny_Tagged(
                        (*this).receiver_.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow())
                    .base
                    .base
                    .base
                    .base
                    .base,
                )
                .op_arrow(),
            )
            .base;
            if IsJSGlobalObject_Tagged_HeapObject(prototype) {
                return DirectHandle_Union_JSObject_JSProxy::new_JSGlobalObject(direct_handle_JSGlobalObject(
                    Cast_JSGlobalObject_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug()),
                    (*this).isolate_,
                ));
            }
        }
        Cast_f455((*this).receiver_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetInterceptor_0(this: *const Self, holder: Tagged_JSObject) -> Tagged_InterceptorInfo {
        JSObject::GetNamedInterceptor(holder.op_arrow())
    }

    #[inline]
    pub unsafe fn GetInterceptor_1(this: *const Self, holder: Tagged_JSObject) -> Tagged_InterceptorInfo {
        if (*this).index_ <= JSObject::kMaxElementIndex as usize {
            JSObject::GetIndexedInterceptor(holder.op_arrow())
        } else {
            JSObject::GetNamedInterceptor(holder.op_arrow())
        }
    }

    #[inline]
    pub unsafe fn GetInterceptor(this: *const Self) -> DirectHandle_InterceptorInfo {
        let holder = Cast_JSObject_JSReceiver_Tagged((*this).holder_.op_deref(), SourceLocation::CurrentIfDebug());
        let result: Tagged_InterceptorInfo =
            if Self::IsElement_Tagged_JSReceiver(this, Tagged_JSReceiver::new_JSObject(holder)) {
                Self::GetInterceptor_1(this, holder)
            } else {
                Self::GetInterceptor_0(this, holder)
            };
        direct_handle_InterceptorInfo(result, (*this).isolate_)
    }
}

impl Object {
    #[inline]
    pub unsafe fn GetProperty_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        name: DirectHandle_Name,
    ) -> MaybeHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it,
            isolate,
            object,
            name,
            LookupIterator::DEFAULT,
        );
        if !LookupIterator::IsFound(&raw const it) {
            return MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(LookupIterator::factory(
                &raw const it,
            )
                as *mut FactoryBase_Factory));
        }
        Self::GetProperty(&raw mut it, false)
    }

    #[inline]
    pub unsafe fn GetElement(isolate: *mut Isolate, object: DirectHandle_JSAny, index: u32) -> MaybeHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor(&raw mut it, isolate, object, index as usize, LookupIterator::DEFAULT);
        if !LookupIterator::IsFound(&raw const it) {
            return MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(LookupIterator::factory(
                &raw const it,
            )
                as *mut FactoryBase_Factory));
        }
        Self::GetProperty(&raw mut it, false)
    }

    #[inline]
    pub unsafe fn SetElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        index: u32,
        value: DirectHandle_Object,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::ctor(&raw mut it, isolate, object, index as usize, LookupIterator::DEFAULT);
        if Self::SetProperty(&raw mut it, value, store_origin::kMaybeKeyed, Just_ShouldThrow(should_throw)).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }

    #[inline]
    pub unsafe fn GetPropertyOrElement_DirectHandle_Name(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        name: DirectHandle_Name,
    ) -> MaybeHandle_Object {
        Self::GetPropertyOrElement(isolate, object, {
            let mut v_1 = rt::room!(PropertyKey);
            PropertyKey::ctor_DirectHandle(&raw mut v_1, isolate, name);
            v_1
        })
    }

    #[inline]
    pub unsafe fn GetPropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        key: PropertyKey,
    ) -> MaybeHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            object,
            key,
            LookupIterator::DEFAULT,
        );
        Self::GetProperty(&raw mut it, false)
    }

    #[inline]
    pub unsafe fn SetPropertyOrElement(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        key: PropertyKey,
        value: DirectHandle_Object,
        should_throw: Maybe_ShouldThrow,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle_Object {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            object,
            key,
            LookupIterator::DEFAULT,
        );
        if Self::SetProperty(&raw mut it, value, store_origin, should_throw).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }
}

impl LookupIterator {
    pub unsafe fn Start_0(this: *mut Self) {
        if IsJSReceiver((*this).lookup_start_object_.op_deref().base) {
            (*this).holder_ =
                Cast_JSReceiver_JSAny_DirectHandle((*this).lookup_start_object_, SourceLocation::CurrentIfDebug());
        } else {
            // Strings are the only non-JSReceiver objects with properties (only
            // elements and 'length') directly on the wrapper. Inline the lookup
            // implementation here.
            if IsString((*this).lookup_start_object_.op_deref().base)
                && (*this)
                    .name_
                    .op_deref()
                    .base
                    .base
                    .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).length_string().base.base.base)
            {
                (*this).has_property_ = true;
                (*this).state_ = Self::STRING_LOOKUP_START_OBJECT;
                return;
            }
            if !Self::check_prototype_chain(this) {
                (*this).has_property_ = false;
                (*this).state_ = Self::NOT_FOUND;
                return;
            }
            (*this).holder_ = direct_handle_JSReceiver(Self::GetRootForNonJSReceiver(this), (*this).isolate_);
        }
        // This is a regular JSReceiver lookup.
        (*this).has_property_ = false;
        (*this).state_ = Self::NOT_FOUND;
        let holder: Tagged_JSReceiver = (*this).holder_.op_deref();
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        (*this).state_ = Self::LookupInHolder_0(this, map, holder);
        if Self::IsFound(this) {
            return;
        }
        Self::NextInternal_0(this, map, holder);
    }

    pub unsafe fn Start_1(this: *mut Self) {
        if IsJSReceiver((*this).lookup_start_object_.op_deref().base) {
            (*this).holder_ =
                Cast_JSReceiver_JSAny_DirectHandle((*this).lookup_start_object_, SourceLocation::CurrentIfDebug());
        } else {
            // Strings are the only non-JSReceiver objects with properties (only
            // elements and 'length') directly on the wrapper. Inline the lookup
            // implementation here.
            if IsString((*this).lookup_start_object_.op_deref().base)
                && (*this).index_
                    < String_::length(
                        Cast_String__JSAny_Tagged(
                            (*this).lookup_start_object_.op_deref(),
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
                (*this).has_property_ = false;
                (*this).state_ = Self::NOT_FOUND;
                return;
            }
            (*this).holder_ = direct_handle_JSReceiver(Self::GetRootForNonJSReceiver(this), (*this).isolate_);
        }
        // This is a regular JSReceiver lookup.
        (*this).has_property_ = false;
        (*this).state_ = Self::NOT_FOUND;
        let holder: Tagged_JSReceiver = (*this).holder_.op_deref();
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        (*this).state_ = Self::LookupInHolder_1(this, map, holder);
        if Self::IsFound(this) {
            return;
        }
        Self::NextInternal_1(this, map, holder);
    }

    pub unsafe fn Next(this: *mut Self) {
        (*this).has_property_ = false;
        let holder: Tagged_JSReceiver = (*this).holder_.op_deref();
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

    pub unsafe fn NextInternal_0(this: *mut Self, orig_map: Tagged_Map, mut holder: Tagged_JSReceiver) {
        let _cmp = base_CmpEQImpl_State_State_State_State_424_ec6b3(Self::NOT_FOUND, (*this).state_);
        rt::check!(_cmp, V8_Fatal, c"NOT_FOUND == state_");
        let mut map = orig_map;
        loop {
            'next: {
                let maybe_holder = Self::NextHolder(this, map);
                if maybe_holder.base.is_null() {
                    let on_1 = (*this).interceptor_state_;
                    match on_1 {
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
                    if holder.base.base.op_ne_1_usize((*this).holder_.op_deref().base.base) {
                        (*this).holder_ = direct_handle_JSReceiver(holder, (*this).isolate_);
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
                    if holder.base.base.op_ne_1_usize((*this).holder_.op_deref().base.base) {
                        (*this).holder_ = direct_handle_JSReceiver(holder, (*this).isolate_);
                    }
                    return;
                }
            }
            if Self::IsFound(this) {
                break;
            }
        }
        (*this).holder_ = direct_handle_JSReceiver(holder, (*this).isolate_);
    }

    pub unsafe fn NextInternal_1(this: *mut Self, orig_map: Tagged_Map, mut holder: Tagged_JSReceiver) {
        let _cmp = base_CmpEQImpl_State_State_State_State_424_ec6b3(Self::NOT_FOUND, (*this).state_);
        rt::check!(_cmp, V8_Fatal, c"NOT_FOUND == state_");
        let mut map = orig_map;
        loop {
            'next: {
                let maybe_holder = Self::NextHolder(this, map);
                if maybe_holder.base.is_null() {
                    let on_1 = (*this).interceptor_state_;
                    match on_1 {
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
                    if holder.base.base.op_ne_1_usize((*this).holder_.op_deref().base.base) {
                        (*this).holder_ = direct_handle_JSReceiver(holder, (*this).isolate_);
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
                    if holder.base.base.op_ne_1_usize((*this).holder_.op_deref().base.base) {
                        (*this).holder_ = direct_handle_JSReceiver(holder, (*this).isolate_);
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
        (*this).holder_ = direct_handle_JSReceiver(holder, (*this).isolate_);
    }

    pub unsafe fn RestartInternal_0(this: *mut Self, interceptor_state: LookupIterator_InterceptorState) {
        (*this).interceptor_state_ = interceptor_state;
        (*this).property_details_ = PropertyDetails::Empty(property_cell_type::kNoCell);
        (*this).number_ = InternalIndex::NotFound();
        Self::Start_0(this);
    }

    pub unsafe fn RestartInternal_1(this: *mut Self, interceptor_state: LookupIterator_InterceptorState) {
        (*this).interceptor_state_ = interceptor_state;
        (*this).property_details_ = PropertyDetails::Empty(property_cell_type::kNoCell);
        (*this).number_ = InternalIndex::NotFound();
        Self::Start_1(this);
    }

    pub unsafe fn RecheckTypedArrayBounds(this: *mut Self) {
        if !Self::IsElement_Tagged_JSReceiver(this, (*this).holder_.op_deref()) {
            // This happens when the index is not an allowed index.
            return;
        }
        let js_object = Cast_JSObject_JSReceiver_Tagged((*this).holder_.op_deref(), SourceLocation::CurrentIfDebug());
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

    pub unsafe fn GetRootForNonJSReceiver(this: *const Self) -> Tagged_JSReceiver {
        let root = Map::prototype(
            Object::GetPrototypeChainRootMap((*this).lookup_start_object_.op_deref().base, (*this).isolate_).op_arrow(),
        )
        .base;
        if IsNull_Tagged_HeapObject(root) {
            Isolate::PushStackTraceAndDie(
                (*this).isolate_,
                c"null prototype chain root".as_ptr(),
                (*this).lookup_start_object_.op_deref().base.base.ptr() as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Cast_JSReceiver_HeapObject_Tagged(root, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn GetReceiverMap(this: *const Self) -> DirectHandle_Map {
        if IsNumber((*this).receiver_.op_deref().base) {
            return DirectHandle_Map::new_Map(FactoryBase_Factory::heap_number_map(
                Self::factory(this) as *mut FactoryBase_Factory
            ));
        }
        direct_handle_Map(
            HeapObject::map(
                Cast_HeapObject_JSAny_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            ),
            (*this).isolate_,
        )
    }

    pub unsafe fn HasAccess(this: *const Self) -> bool {
        Isolate::MayAccess(
            (*this).isolate_,
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
            Self::GetHolder_JSObject(this),
        )
    }

    pub unsafe fn ReloadPropertyInformation_0(this: *mut Self) {
        (*this).state_ = Self::BEFORE_PROPERTY;
        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kUninitialized;
        (*this).state_ = Self::LookupInHolder_0(
            this,
            HeapObject::map((*this).holder_.op_arrow().op_arrow().op_arrow() as *const HeapObject),
            (*this).holder_.op_deref(),
        );
    }

    pub unsafe fn ReloadPropertyInformation_1(this: *mut Self) {
        (*this).state_ = Self::BEFORE_PROPERTY;
        (*this).interceptor_state_ = lookup_iterator_interceptor_state::kUninitialized;
        (*this).state_ = Self::LookupInHolder_1(
            this,
            HeapObject::map((*this).holder_.op_arrow().op_arrow().op_arrow() as *const HeapObject),
            (*this).holder_.op_deref(),
        );
    }

    // static
    pub unsafe fn InternalUpdateProtector(
        isolate: *mut Isolate,
        receiver_generic: DirectHandle_JSAny,
        name: DirectHandle_Name,
        value: MaybeDirectHandle_Object,
        old_value: MaybeDirectHandle_Object,
    ) {
        if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
            return;
        }
        if !IsJSObject(receiver_generic.op_deref().base) {
            return;
        }
        let receiver = Cast_JSObject_JSAny_DirectHandle(receiver_generic, SourceLocation::CurrentIfDebug());
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if name.op_deref().base.base.op_eq_1_usize(roots.constructor_string().base.base.base) {
            // Setting the constructor property could change an instance's @@species
            if IsJSArray_Tagged_HeapObject(receiver.op_deref().base) {
                if !Protectors::IsArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArrayInstanceConstructorModified);
                Protectors::InvalidateArraySpeciesLookupChain(isolate);
                return;
            } else if IsJSPromise_Tagged_HeapObject(receiver.op_deref().base) {
                if !Protectors::IsPromiseSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidatePromiseSpeciesLookupChain(isolate);
                return;
            } else if IsJSRegExp_Tagged_HeapObject(receiver.op_deref().base) {
                if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateRegExpSpeciesLookupChain(isolate);
                return;
            } else if IsJSTypedArray_Tagged_HeapObject(receiver.op_deref().base) {
                if !Protectors::IsTypedArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateTypedArraySpeciesLookupChain(isolate);
                return;
            }
            if Map::is_prototype_map(
                HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) {
                // Setting the constructor of any prototype with the @@species protector
                // (of any realm) also needs to invalidate the protector.
                if Isolate::IsInCreationContext(
                    isolate,
                    Cast_JSObject_JSObject_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()),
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
                } else if IsJSPromisePrototype(receiver.op_deref().base) {
                    if !Protectors::IsPromiseSpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Protectors::InvalidatePromiseSpeciesLookupChain(isolate);
                } else if IsJSRegExpPrototype(receiver.op_deref().base) {
                    if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Protectors::InvalidateRegExpSpeciesLookupChain(isolate);
                } else if IsJSTypedArrayPrototype(receiver.op_deref().base) {
                    if !Protectors::IsTypedArraySpeciesLookupChainIntact(isolate) {
                        return;
                    }
                    Protectors::InvalidateTypedArraySpeciesLookupChain(isolate);
                }
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.next_string().base.base.base) {
            if IsJSArrayIterator(receiver.op_deref().base) || IsJSArrayIteratorPrototype(receiver.op_deref().base) {
                // Setting the next property of %ArrayIteratorPrototype% also needs to
                // invalidate the array iterator protector.
                if !Protectors::IsArrayIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateArrayIteratorLookupChain(isolate);
            } else if IsJSMapIterator_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSMapIteratorPrototype(receiver.op_deref().base)
            {
                if !Protectors::IsMapIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateMapIteratorLookupChain(isolate);
            } else if IsJSSetIterator_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSSetIteratorPrototype(receiver.op_deref().base)
            {
                if !Protectors::IsSetIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateSetIteratorLookupChain(isolate);
            } else if IsJSStringIterator(receiver.op_deref().base)
                || IsJSStringIteratorPrototype(receiver.op_deref().base)
            {
                // Setting the next property of %StringIteratorPrototype% invalidates the
                // string iterator protector.
                if !Protectors::IsStringIteratorLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateStringIteratorLookupChain(isolate);
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.species_symbol().base.base.base) {
            // Setting the Symbol.species property of any Array, Promise or TypedArray
            // constructor invalidates the @@species protector
            if IsJSArrayConstructor(receiver.op_deref().base) {
                if !Protectors::IsArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kArraySpeciesModified);
                Protectors::InvalidateArraySpeciesLookupChain(isolate);
            } else if IsJSPromiseConstructor(receiver.op_deref().base) {
                if !Protectors::IsPromiseSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidatePromiseSpeciesLookupChain(isolate);
            } else if IsJSRegExpConstructor(receiver.op_deref().base) {
                if !Protectors::IsRegExpSpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateRegExpSpeciesLookupChain(isolate);
            } else if IsTypedArrayConstructor(receiver.op_deref().base) {
                if !Protectors::IsTypedArraySpeciesLookupChainIntact(isolate) {
                    return;
                }
                Protectors::InvalidateTypedArraySpeciesLookupChain(isolate);
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.is_concat_spreadable_symbol().base.base.base) {
            if !Protectors::IsIsConcatSpreadableLookupChainIntact(isolate) {
                return;
            }
            Protectors::InvalidateIsConcatSpreadableLookupChain(isolate);
        } else if name.op_deref().base.base.op_eq_1_usize(roots.iterator_symbol().base.base.base) {
            if IsJSArray_Tagged_HeapObject(receiver.op_deref().base) {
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
                let mut the_old_value = DirectHandle_Object::new();
                let mut the_value = DirectHandle_Object::new();
                if old_value.To_Object(&raw mut the_old_value)
                    && value.To_Object(&raw mut the_value)
                    && the_old_value.is_identical_to_Object_DirectHandle_Object(the_value)
                {
                    return;
                }
                Protectors::InvalidateArrayIteratorLookupChain(isolate);
            } else if IsJSSet_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSSetIterator_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSSetIteratorPrototype(receiver.op_deref().base)
                || IsJSSetPrototype(receiver.op_deref().base)
            {
                if Protectors::IsSetIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateSetIteratorLookupChain(isolate);
                }
            } else if IsJSMapIterator_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSMapIteratorPrototype(receiver.op_deref().base)
            {
                if Protectors::IsMapIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateMapIteratorLookupChain(isolate);
                }
            } else if IsJSIteratorPrototype(receiver.op_deref().base) {
                if Protectors::IsMapIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateMapIteratorLookupChain(isolate);
                }
                if Protectors::IsSetIteratorLookupChainIntact(isolate) {
                    Protectors::InvalidateSetIteratorLookupChain(isolate);
                }
            } else if Isolate::IsInCreationContext(
                isolate,
                receiver.op_deref(),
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
        } else if name.op_deref().base.base.op_eq_1_usize(roots.resolve_string().base.base.base) {
            if !Protectors::IsPromiseResolveLookupChainIntact(isolate) {
                return;
            }
            // Setting the "resolve" property on any %Promise% intrinsic object
            // invalidates the Promise.resolve protector.
            if IsJSPromiseConstructor(receiver.op_deref().base) {
                Protectors::InvalidatePromiseResolveLookupChain(isolate);
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.then_string().base.base.base) {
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
            if IsJSPromise_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSObjectPrototype(receiver.op_deref().base)
                || IsJSPromisePrototype(receiver.op_deref().base)
            {
                Protectors::InvalidatePromiseThenLookupChain(isolate);
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.match_all_symbol().base.base.base)
            || name.op_deref().base.base.op_eq_1_usize(roots.replace_symbol().base.base.base)
            || name.op_deref().base.base.op_eq_1_usize(roots.split_symbol().base.base.base)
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
                HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) && (IsJSPrimitiveWrapper_Tagged_HeapObject(receiver.op_deref().base)
                || IsJSObjectPrototype(receiver.op_deref().base))
            {
                Protectors::InvalidateNumberStringNotRegexpLike(isolate);
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.to_primitive_symbol().base.base.base) {
            if !Protectors::IsStringWrapperToPrimitiveIntact(isolate) {
                return;
            }
            if Isolate::IsInCreationContext(isolate, receiver.op_deref(), Context::INITIAL_STRING_PROTOTYPE_INDEX)
                || Isolate::IsInCreationContext(isolate, receiver.op_deref(), Context::INITIAL_OBJECT_PROTOTYPE_INDEX)
                || IsStringWrapper_Tagged_HeapObject(receiver.op_deref().base)
            {
                Protectors::InvalidateStringWrapperToPrimitive(isolate);
            }
        } else if name.op_deref().base.base.op_eq_1_usize(roots.valueOf_string().base.base.base) {
            if !Protectors::IsStringWrapperToPrimitiveIntact(isolate) {
                return;
            }
            if Isolate::IsInCreationContext(isolate, receiver.op_deref(), Context::INITIAL_STRING_PROTOTYPE_INDEX)
                || IsStringWrapper_Tagged_HeapObject(receiver.op_deref().base)
            {
                Protectors::InvalidateStringWrapperToPrimitive(isolate);
            }
        }
    }

    pub unsafe fn PrepareForDataProperty(this: *mut Self, value: DirectHandle_Object) {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        let holder = Self::GetHolder_JSReceiver(this);
        if IsJSProxy_Tagged_HeapObject(holder.op_deref().base) {
            return;
        }
        if Self::IsElement_Tagged_JSReceiver(this, holder.op_deref()) {
            let holder_obj = Cast_JSObject_JSReceiver_DirectHandle(holder, SourceLocation::CurrentIfDebug());
            let kind = JSObject::GetElementsKind(holder_obj.op_arrow().op_arrow().op_arrow());
            let mut to = Object::OptimalElementsKind(value.op_deref());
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
        if IsJSGlobalObject_Tagged_HeapObject(holder.op_deref().base) {
            let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                JSGlobalObject::global_dictionary(
                    Cast_JSGlobalObject_JSReceiver_Tagged(holder.op_deref(), SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    kAcquireLoad,
                ),
                Self::isolate(this),
            );
            let cell = DirectHandle_PropertyCell::new(
                GlobalDictionary::CellAt(dictionary.op_arrow().op_arrow().op_arrow(), Self::dictionary_entry(this)),
                Self::isolate(this),
            );
            (*this).property_details_ = PropertyCell::property_details(cell.op_arrow().op_arrow().op_arrow());
            PropertyCell::PrepareForAndSetValue(
                Self::isolate(this),
                dictionary,
                Self::dictionary_entry(this),
                value,
                (*this).property_details_,
            );
            return;
        }
        let mut new_constness: PropertyConstness = property_constness::kConst;
        if Self::constness(this) == property_constness::kConst {
            // Check that current value matches new value otherwise we should make
            // the property mutable.
            if JSReceiver::HasFastProperties(holder.op_arrow().op_arrow().op_arrow()) {
                if !Self::CanStayConst(this, value.op_deref()) {
                    new_constness = property_constness::kMutable;
                }
            }
        }
        if !JSReceiver::HasFastProperties(holder.op_arrow().op_arrow().op_arrow()) {
            return;
        }
        let holder_obj = Cast_JSObject_JSReceiver_DirectHandle(holder, SourceLocation::CurrentIfDebug());
        let old_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(holder.op_arrow().op_arrow().op_arrow() as *const HeapObject),
            (*this).isolate_,
        );
        let mut new_map = Map::Update((*this).isolate_, DirectHandle_Map::new_Map(old_map));
        if !Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
            new_map = Map::PrepareForDataProperty(
                Self::isolate(this),
                new_map,
                Self::descriptor_number(this),
                new_constness,
                value,
            );
            if old_map.base.is_identical_to_Map(new_map) {
                // Update the property details if the representation was None.
                if Self::constness(this) != new_constness || Self::representation(this).IsNone() {
                    (*this).property_details_ = DescriptorArray::GetDetails(
                        Map::instance_descriptors(new_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                        Self::descriptor_number(this),
                    );
                }
                return;
            }
        }
        JSObject::MigrateToMap((*this).isolate_, holder_obj, new_map, 0);
        Self::ReloadPropertyInformation_0(this);
    }

    pub unsafe fn ReconfigureDataProperty(this: *mut Self, value: DirectHandle_Object, attributes: PropertyAttributes) {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        let holder = Self::GetHolder_JSReceiver(this);
        if IsWasmObject_Tagged_HeapObject(holder.op_deref().base) {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        // Property details can never change for private properties.
        if IsJSProxy_Tagged_HeapObject(holder.op_deref().base) {
            return;
        }
        let holder_obj = Cast_JSObject_JSReceiver_DirectHandle(holder, SourceLocation::CurrentIfDebug());
        if Self::IsElement_Tagged_JSReceiver(this, holder.op_deref()) {
            let elements = DirectHandle_FixedArrayBase::new_Tagged_FixedArrayBase(
                JSObject::elements(holder_obj.op_arrow().op_arrow().op_arrow()),
                Self::isolate(this),
            );
            let this_1 = JSObject::GetElementsAccessor(holder_obj.op_arrow().op_arrow().op_arrow());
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
        } else if JSReceiver::HasFastProperties(holder_obj.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
                HeapObject::map(&raw const (*holder_obj.op_arrow().op_arrow().op_arrow()).base.base),
                (*this).isolate_,
            );
            // Force mutable to avoid changing constant value by reconfiguring
            // kData -> kAccessor -> kData.
            let mut new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
                (*this).isolate_,
                old_map,
                Self::descriptor_number(this),
                property_kind::kData,
                attributes,
                property_constness::kMutable,
            ));
            if !Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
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
        if !Self::IsElement_Tagged_JSReceiver(this, holder.op_deref())
            && !JSReceiver::HasFastProperties(holder_obj.op_arrow().op_arrow().op_arrow() as *const JSReceiver)
        {
            if Map::is_prototype_map(
                HeapObject::map(&raw const (*holder_obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) && ((((*this).property_details_.attributes() as i32 & READ_ONLY as i32) == 0
                && (attributes as i32 & READ_ONLY as i32) != 0)
                || ((*this).property_details_.attributes() as i32 & DONT_ENUM as i32)
                    != (attributes as i32 & DONT_ENUM as i32))
            {
                // Invalidate prototype validity cell when a property is reconfigured
                // from writable to read-only as this may invalidate transitioning store
                // IC handlers.
                // Invalidate prototype validity cell when a property changes
                // enumerability to clear the prototype chain enum cache.
                JSObject::InvalidatePrototypeChains(HeapObject::map(
                    holder.op_arrow().op_arrow().op_arrow() as *const HeapObject
                ));
            }
            if IsJSGlobalObject_Tagged_HeapObject(holder_obj.op_deref().base) {
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                    property_kind::kData,
                    attributes,
                    property_cell_type::kMutable,
                    0,
                );
                let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                    JSGlobalObject::global_dictionary(
                        Cast_JSGlobalObject_JSObject_Tagged(holder_obj.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow(),
                        kAcquireLoad,
                    ),
                    Self::isolate(this),
                );
                let cell = DirectHandle_PropertyCell::new_PropertyCell(PropertyCell::PrepareForAndSetValue(
                    Self::isolate(this),
                    dictionary,
                    Self::dictionary_entry(this),
                    value,
                    details,
                ));
                (*this).property_details_ = PropertyCell::property_details(cell.op_arrow().op_arrow().op_arrow());
            } else {
                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    attributes,
                    property_constness::kMutable,
                    0,
                );
                let dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                    JSReceiver::property_dictionary(holder_obj.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                    Self::isolate(this),
                );
                let original_details = Dictionary_NameDictionary_67b6::DetailsAt(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    Self::dictionary_entry(this),
                );
                let enumeration_index: i32 = original_details.dictionary_index();
                details = details.set_index(enumeration_index);
                Dictionary_NameDictionary_67b6::SetEntry(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    Self::dictionary_entry(this),
                    Tagged_Object::new_TaggedImpl_1_usize(Self::name(this).op_deref().base.base),
                    value.op_deref(),
                    details,
                );
                (*this).property_details_ = details;
            }
            (*this).state_ = Self::DATA;
        }
        Self::WriteDataValue(this, value, true);
    }

    // Can only be called when the receiver is a JSObject, or when the name is a
    // private field, otherwise JSProxy has to be handled via a trap.
    // Adding properties to primitive values is not observable.
    pub unsafe fn PrepareTransitionToDataProperty(
        this: *mut Self,
        receiver: DirectHandle_Union_JSObject_JSProxy,
        value: DirectHandle_Object,
        mut attributes: PropertyAttributes,
        store_origin: StoreOrigin,
    ) {
        if (*this).state_ as i32 == Self::TRANSITION as i32 {
            return;
        }
        if !Self::IsElement(this)
            && Name::IsAnyPrivate(Self::name_for_transition(this).op_arrow().op_arrow().op_arrow())
        {
            attributes = (attributes as i32 | DONT_ENUM as i32) as PropertyAttributes;
        }
        let mut map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(receiver.op_arrow().op_arrow().base.op_arrow()),
            (*this).isolate_,
        );
        // Migrate to the newest map before storing the property.
        map = Map::Update(Self::isolate(this), map);
        // Dictionary maps can always have additional data properties.
        if Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()) {
            (*this).state_ = Self::TRANSITION;
            if IsJSGlobalObjectMap(map.op_deref()) {
                // Don't set enumeration index (it will be set during value store).
                (*this).property_details_ = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                    property_kind::kData,
                    attributes,
                    PropertyCell::InitialType((*this).isolate_, value.op_deref()),
                    0,
                );
                (*this).transition_ = DirectHandle_Union_Map_PropertyCell::new_PropertyCell(Factory::NewPropertyCell(
                    Isolate::factory((*this).isolate_),
                    Self::name_for_transition(this),
                    (*this).property_details_,
                    value,
                    allocation_type::kOld,
                ));
                (*this).has_property_ = true;
            } else {
                // Don't set enumeration index (it will be set during value store).
                (*this).property_details_ = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                    property_kind::kData,
                    attributes,
                    PropertyDetails::kConstIfDictConstnessTracking,
                    0,
                );
                (*this).transition_ = DirectHandle_Union_Map_PropertyCell::new_Map(map);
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
        (*this).transition_ = DirectHandle_Union_Map_PropertyCell::new_Map(transition);
        if Map::is_dictionary_map(transition.op_arrow().op_arrow().op_arrow()) {
            // Don't set enumeration index (it will be set during value store).
            (*this).property_details_ = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                attributes,
                PropertyDetails::kConstIfDictConstnessTracking,
                0,
            );
        } else {
            (*this).property_details_ = Map::GetLastDescriptorDetails(transition.op_arrow().op_arrow().op_arrow());
            (*this).has_property_ = true;
        }
    }

    pub unsafe fn ApplyTransitionToDataProperty(
        this: *mut Self,
        receiver: DirectHandle_Union_JSObject_JSProxy,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        (*this).holder_ = DirectHandle_JSReceiver::new_Union_JSObject_JSProxy(receiver);
        if IsJSGlobalObject_Tagged_HeapObject(receiver.op_deref().base) {
            JSObject::InvalidatePrototypeChains(HeapObject::map(receiver.op_arrow().op_arrow().base.op_arrow()));
            // Install a property cell.
            let global = Cast_JSGlobalObject_3f8b(receiver, SourceLocation::CurrentIfDebug());
            let mut dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(
                JSGlobalObject::global_dictionary(global.op_arrow().op_arrow().op_arrow(), kAcquireLoad),
                (*this).isolate_,
            );
            if !BaseNameDictionary_GlobalDictionary_1cb1::Add_DirectHandle(
                (*this).isolate_,
                dictionary,
                Self::name(this),
                DirectHandle_Object::new_PropertyCell_DirectHandle_PropertyCell(Self::transition_cell(this)),
                (*this).property_details_,
                &raw mut (*this).number_,
            )
            .To_GlobalDictionary(&raw mut dictionary)
            {
                return Nothing_bool();
            }
            JSGlobalObject::set_global_dictionary(
                global.op_arrow().op_arrow().op_arrow(),
                dictionary.op_deref(),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
            // Reload details containing proper enumeration index value.
            (*this).property_details_ =
                PropertyCell::property_details(Self::transition_cell(this).op_arrow().op_arrow().op_arrow());
            (*this).has_property_ = true;
            (*this).state_ = Self::DATA;
            return Just_bool_148(true);
        }
        let transition = Self::transition_map(this);
        let simple_transition: bool = Map::GetBackPointer(transition.op_arrow().op_arrow().op_arrow())
            .base
            .op_eq_1_usize(HeapObject::map(receiver.op_arrow().op_arrow().base.op_arrow()).base.base);
        if (*this).configuration_ as i32 == Self::DEFAULT as i32
            && !Map::is_dictionary_map(transition.op_arrow().op_arrow().op_arrow())
            && !Map::is_prototype_map(transition.op_arrow().op_arrow().op_arrow())
            && !Map::IsPrototypeValidityCellValid(transition.op_arrow().op_arrow().op_arrow())
        {
            // Only LookupIterator instances with DEFAULT (full prototype chain)
            // configuration can produce valid transition handler maps.
            // Note that it doesn't make sense to prepare a fast property transition
            // handler for prototype maps because they are not going to be reused
            // anyway.
            let validity_cell =
                DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
                    transition,
                    Self::isolate(this),
                    std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
                ));
            Map::set_prototype_validity_cell(
                transition.op_arrow().op_arrow().op_arrow(),
                validity_cell.op_deref(),
                kRelaxedStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        if !IsJSProxy_Tagged_HeapObject(receiver.op_deref().base) {
            JSObject::MigrateToMap(
                (*this).isolate_,
                Cast_JSObject_d6f1(receiver, SourceLocation::CurrentIfDebug()),
                transition,
                0,
            );
        }
        if simple_transition {
            (*this).number_ = Map::LastAdded(transition.op_arrow().op_arrow().op_arrow());
            (*this).property_details_ = Map::GetLastDescriptorDetails(transition.op_arrow().op_arrow().op_arrow());
            (*this).state_ = Self::DATA;
        } else if Map::is_dictionary_map(HeapObject::map(receiver.op_arrow().op_arrow().base.op_arrow()).op_arrow()) {
            if Map::is_prototype_map(HeapObject::map(receiver.op_arrow().op_arrow().base.op_arrow()).op_arrow())
                && IsJSObject_Tagged_HeapObject(receiver.op_deref().base)
            {
                JSObject::InvalidatePrototypeChains(HeapObject::map(receiver.op_arrow().op_arrow().base.op_arrow()));
            }
            let mut dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                JSReceiver::property_dictionary(
                    Cast_JSReceiver_79a3(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                ),
                (*this).isolate_,
            );
            if !BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
                Self::isolate(this),
                dictionary,
                Self::name(this),
                DirectHandle_Object::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(Isolate::factory(
                    (*this).isolate_,
                )
                    as *mut FactoryBase_Factory)),
                (*this).property_details_,
                &raw mut (*this).number_,
            )
            .To_NameDictionary(&raw mut dictionary)
            {
                return Nothing_bool();
            }
            JSReceiver::SetProperties(
                Cast_JSReceiver_79a3(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                Tagged_3308::new_NameDictionary(dictionary.op_deref()),
            );
            // TODO(pthier): Add flags to swiss dictionaries.
            if Name::IsInteresting(Self::name(this).op_arrow().op_arrow().op_arrow(), Self::isolate(this)) {
                NameDictionary::set_may_have_interesting_properties(dictionary.op_arrow().op_arrow().op_arrow(), true);
            }
            // Reload details containing proper enumeration index value.
            (*this).property_details_ = Dictionary_NameDictionary_67b6::DetailsAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                (*this).number_,
            );
            (*this).has_property_ = true;
            (*this).state_ = Self::DATA;
        } else {
            Self::ReloadPropertyInformation_0(this);
        }
        Just_bool_148(true)
    }

    pub unsafe fn Delete(this: *mut Self) {
        rt::check!(
            AllowJSObjectModification::IsAllowed((*this).isolate_),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate_)"
        );
        let holder = Cast_JSReceiver_335f((*this).holder_, SourceLocation::CurrentIfDebug());
        if Self::IsElement_Tagged_JSReceiver(this, holder.op_deref()) {
            let object = Cast_JSObject_JSReceiver_DirectHandle(holder, SourceLocation::CurrentIfDebug());
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
            ((**(accessor as *const *const ElementsAccessor_vtable)).Delete)(
                accessor,
                (*this).isolate_,
                rt::same_bytes(object),
                rt::same_bytes((*this).number_),
            );
        } else {
            let is_prototype_map = Map::is_prototype_map(
                HeapObject::map(holder.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            );
            let mode: PropertyNormalizationMode =
                if is_prototype_map { KEEP_INOBJECT_PROPERTIES } else { CLEAR_INOBJECT_PROPERTIES };
            if JSReceiver::HasFastProperties(holder.op_arrow().op_arrow().op_arrow()) {
                JSObject::NormalizeProperties(
                    (*this).isolate_,
                    Cast_JSObject_JSReceiver_DirectHandle(holder, SourceLocation::CurrentIfDebug()),
                    mode,
                    0,
                    c"DeletingProperty".as_ptr(),
                );
                Self::ReloadPropertyInformation_0(this);
            }
            JSReceiver::DeleteNormalizedProperty(holder, Self::dictionary_entry(this));
            if IsJSObject_Tagged_HeapObject(holder.op_deref().base) {
                JSObject::ReoptimizeIfPrototype(Cast_JSObject_JSReceiver_DirectHandle(
                    holder,
                    SourceLocation::CurrentIfDebug(),
                ));
            }
        }
        (*this).state_ = Self::NOT_FOUND;
    }

    pub unsafe fn TransitionToAccessorProperty(
        this: *mut Self,
        getter: DirectHandle_Object,
        setter: DirectHandle_Object,
        mut attributes: PropertyAttributes,
    ) -> Maybe_bool {
        // Can only be called when the receiver is a JSObject. JSProxy has to be
        // handled via a trap. Adding properties to primitive values is not
        // observable.
        let receiver = Self::GetStoreTarget_JSObject(this);
        if !Self::IsElement(this) && Name::IsAnyPrivate(Self::name(this).op_arrow().op_arrow().op_arrow()) {
            attributes = (attributes as i32 | DONT_ENUM as i32) as PropertyAttributes;
        }
        if !Self::IsElement_Tagged_JSReceiver(this, Tagged_JSReceiver::new_JSObject(receiver.op_deref()))
            && !Map::is_dictionary_map(
                HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            )
        {
            let old_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
                HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base),
                (*this).isolate_,
            );
            if !(*this).holder_.is_identical_to_JSObject_DirectHandle_JSObject(receiver) {
                (*this).holder_ = DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(receiver);
                (*this).state_ = Self::NOT_FOUND;
            } else if (*this).state_ as i32 == Self::INTERCEPTOR as i32 {
                Self::LookupInRegularHolder_0(this, old_map.op_deref(), (*this).holder_.op_deref());
            }
            let new_map = Map::TransitionToAccessorProperty(
                (*this).isolate_,
                old_map,
                (*this).name_,
                (*this).number_,
                getter,
                setter,
                attributes,
            );
            let simple_transition: bool =
                Map::GetBackPointer(new_map.op_arrow().op_arrow().op_arrow()).base.op_eq_1_usize(
                    HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).base.base,
                );
            JSObject::MigrateToMap((*this).isolate_, receiver, new_map, 0);
            if simple_transition {
                (*this).number_ = Map::LastAdded(new_map.op_arrow().op_arrow().op_arrow());
                (*this).property_details_ = Map::GetLastDescriptorDetails(new_map.op_arrow().op_arrow().op_arrow());
                (*this).state_ = Self::ACCESSOR;
                return Just_bool_148(true);
            }
            Self::ReloadPropertyInformation_0(this);
            if !Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
                return Just_bool_148(true);
            }
        }
        let mut pair = DirectHandle_AccessorPair::new();
        if Self::state(this) as i32 == Self::ACCESSOR as i32
            && TryCast_AccessorPair_Object_DirectHandle(Self::GetAccessors(this), &raw mut pair)
        {
            // If the component and attributes are identical, nothing has to be done.
            if AccessorPair::Equals(pair.op_arrow().op_arrow().op_arrow(), getter.op_deref(), setter.op_deref()) {
                if Self::property_details(this).attributes() as i32 == attributes as i32 {
                    if !Self::IsElement_Tagged_JSReceiver(this, Tagged_JSReceiver::new_JSObject(receiver.op_deref())) {
                        JSObject::ReoptimizeIfPrototype(receiver);
                    }
                    return Just_bool_148(true);
                }
            } else {
                pair = AccessorPair::Copy_(Self::isolate(this), pair);
                AccessorPair::SetComponents(
                    pair.op_arrow().op_arrow().op_arrow(),
                    getter.op_deref(),
                    setter.op_deref(),
                );
            }
        } else {
            pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
            AccessorPair::SetComponents(pair.op_arrow().op_arrow().op_arrow(), getter.op_deref(), setter.op_deref());
        }
        let result = Self::TransitionToAccessorPair(this, DirectHandle_Object::new_AccessorPair(pair), attributes);
        result
    }

    pub unsafe fn TransitionToAccessorPair(
        this: *mut Self,
        pair: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> Maybe_bool {
        let receiver = Self::GetStoreTarget_JSObject(this);
        (*this).holder_ = DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(receiver);
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            attributes,
            property_cell_type::kMutable,
            0,
        );
        if Self::IsElement_Tagged_JSReceiver(this, Tagged_JSReceiver::new_JSObject(receiver.op_deref())) {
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
            JSObject::RequireSlowElements(receiver.op_arrow().op_arrow().op_arrow(), dictionary.op_deref());
            if JSObject::HasSlowArgumentsElements(receiver.op_arrow().op_arrow().op_arrow()) {
                let parameter_map = Cast_d283(
                    JSObject::elements(receiver.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*parameter_map.op_arrow()).base.base,
                ));
                if (*this).number_.is_found() && (*this).number_.as_uint32() < length {
                    SloppyArgumentsElements::set_mapped_entries(
                        parameter_map.op_arrow(),
                        (*this).number_.as_int() as u32,
                        Tagged_Union_Smi_Hole::new_ReadOnly_TheHole(
                            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).the_hole_value(),
                        ),
                    );
                }
                SloppyArgumentsElements::set_arguments(
                    parameter_map.op_arrow(),
                    Tagged_803d::new_NumberDictionary(dictionary.op_deref()),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                JSObject::set_elements(
                    receiver.op_arrow().op_arrow().op_arrow(),
                    Tagged_FixedArrayBase::new_NumberDictionary(dictionary.op_deref()),
                    UPDATE_WRITE_BARRIER,
                );
            }
            Self::ReloadPropertyInformation_1(this);
        } else {
            let mut mode: PropertyNormalizationMode = CLEAR_INOBJECT_PROPERTIES;
            if Map::is_prototype_map(
                HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) {
                JSObject::InvalidatePrototypeChains(HeapObject::map(
                    &raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                mode = KEEP_INOBJECT_PROPERTIES;
            }
            // Normalize object to make this operation simple.
            JSObject::NormalizeProperties((*this).isolate_, receiver, mode, 0, c"TransitionToAccessorPair".as_ptr());
            if JSObject::SetNormalizedProperty(receiver, (*this).name_, pair, details).IsEmpty() {
                return Nothing_bool();
            }
            JSObject::ReoptimizeIfPrototype(receiver);
            Self::ReloadPropertyInformation_0(this);
        }
        Just_bool_148(true)
    }

    pub unsafe fn GetHolderForApi(this: *const Self) -> Tagged_JSObject {
        GetHolderForApi(Cast_JSObject_JSReceiver_Tagged((*this).holder_.op_deref(), SourceLocation::CurrentIfDebug()))
    }

    pub unsafe fn HolderIsReceiver(this: *const Self) -> bool {
        // Optimization that only works if configuration_ is not mutable.
        if !Self::check_prototype_chain(this) {
            return true;
        }
        (*this).receiver_.op_deref().base.base.op_eq_1_usize((*this).holder_.op_deref().base.base)
    }

    pub unsafe fn HolderIsReceiverOrHiddenPrototype(this: *const Self) -> bool {
        // Optimization that only works if configuration_ is not mutable.
        if !Self::check_prototype_chain(this) {
            return true;
        }
        if (*this).receiver_.op_deref().base.base.op_eq_1_usize((*this).holder_.op_deref().base.base) {
            return true;
        }
        if !IsJSGlobalProxy((*this).receiver_.op_deref().base) {
            return false;
        }
        Map::prototype(
            HeapObject::map(
                &raw const (*Cast_JSGlobalProxy_JSAny_DirectHandle(
                    (*this).receiver_,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .op_arrow()
                .op_arrow())
                .base
                .base
                .base
                .base
                .base,
            )
            .op_arrow(),
        )
        .base
        .base
        .op_eq_1_usize((*this).holder_.op_deref().base.base)
    }

    pub unsafe fn FetchValue(this: *const Self, allow_allocation: AllowAllocation) -> DirectHandle_Object {
        let mut result = Tagged_Object::new();
        if Self::IsElement_Tagged_JSReceiver(this, (*this).holder_.op_deref()) {
            let holder = Self::GetHolder_JSObject(this);
            let accessor = JSObject::GetElementsAccessor(holder.op_arrow().op_arrow().op_arrow());
            return DirectHandle_Object::new_Object(((**(accessor as *const *const ElementsAccessor_vtable)).Get)(
                accessor,
                (*this).isolate_,
                rt::same_bytes(holder),
                rt::same_bytes((*this).number_),
            ));
        } else if IsJSGlobalObject_Tagged_HeapObject((*this).holder_.op_deref().base) {
            let holder = Self::GetHolder_JSGlobalObject(this);
            result = GlobalDictionary::ValueAt(
                JSGlobalObject::global_dictionary(holder.op_arrow().op_arrow().op_arrow(), kAcquireLoad).op_arrow(),
                Self::dictionary_entry(this),
            );
        } else if !JSReceiver::HasFastProperties((*this).holder_.op_arrow().op_arrow().op_arrow()) {
            result = Dictionary_NameDictionary_67b6::ValueAt(
                &raw mut (*JSReceiver::property_dictionary((*this).holder_.op_arrow().op_arrow().op_arrow())
                    .op_arrow())
                .base
                .base,
                Self::dictionary_entry(this),
            );
        } else if (*this).property_details_.location() == property_location::kField {
            let holder = Self::GetHolder_JSObject(this);
            let field_index = FieldIndex::ForDetails(
                HeapObject::map(&raw const (*holder.op_arrow().op_arrow().op_arrow()).base.base),
                (*this).property_details_,
            );
            if !*AllowAllocation::to_bool_ref(&raw const allow_allocation) && field_index.is_double() {
                return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                    (*this).isolate_,
                )
                    as *mut FactoryBase_Factory));
            }
            return DirectHandle_Object::new_JSAny(JSObject::FastPropertyAt(
                (*this).isolate_,
                holder,
                (*this).property_details_.representation(),
                field_index,
            ));
        } else {
            result = DescriptorArray::GetStrongValue(
                Map::instance_descriptors(
                    HeapObject::map((*this).holder_.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
                )
                .op_arrow(),
                Self::descriptor_number(this),
            );
        }
        direct_handle_Object(result, (*this).isolate_)
    }

    pub unsafe fn CanStayConst(this: *const Self, value: Tagged_Object) -> bool {
        if IsUninitializedHole(value) {
            // Storing uninitialized value means that we are preparing for a computed
            // property value in an object literal. The initializing store will follow
            // and it will properly update constness based on the actual value.
            return true;
        }
        let holder = Self::GetHolder_JSObject(this);
        let field_index = FieldIndex::ForDetails(
            HeapObject::map(&raw const (*holder.op_arrow().op_arrow().op_arrow()).base.base),
            (*this).property_details_,
        );
        if (*this).property_details_.representation().IsDouble() {
            if !IsNumber(value) {
                return false;
            }
            let current_value = JSObject::RawFastPropertyAt(holder.op_arrow().op_arrow().op_arrow(), field_index).base;
            // Only allow initializing stores to uninitialized heap numbers
            // to stay constant.
            if IsUninitializedHeapNumber(current_value) {
                return true;
            }
            return false;
        }
        let current_value = JSObject::RawFastPropertyAt(holder.op_arrow().op_arrow().op_arrow(), field_index).base;
        IsUninitializedHole(current_value)
    }

    pub unsafe fn DictCanStayConst(this: *const Self, value: Tagged_Object) -> bool {
        if IsUninitializedHole(value) {
            // Storing uninitialized value means that we are preparing for a computed
            // property value in an object literal. The initializing store will follow
            // and it will properly update constness based on the actual value.
            return true;
        }
        let holder = Self::GetHolder_JSReceiver(this);
        let mut current_value = Tagged_Object::new();
        let dict = JSReceiver::property_dictionary(holder.op_arrow().op_arrow().op_arrow());
        current_value = Dictionary_NameDictionary_67b6::ValueAt(
            &raw mut (*dict.op_arrow()).base.base,
            Self::dictionary_entry(this),
        );
        IsUninitializedHole(current_value)
    }

    pub unsafe fn GetFieldDescriptorIndex(this: *const Self) -> InternalIndex { Self::descriptor_number(this) }

    pub unsafe fn GetAccessorIndex(this: *const Self) -> InternalIndex { Self::descriptor_number(this) }

    pub unsafe fn GetFieldIndex(this: *const Self) -> FieldIndex {
        FieldIndex::ForDetails(
            HeapObject::map((*this).holder_.op_arrow().op_arrow().op_arrow() as *const HeapObject),
            (*this).property_details_,
        )
    }

    pub unsafe fn GetPropertyCell(this: *const Self) -> DirectHandle_PropertyCell {
        let holder = Self::GetHolder_JSGlobalObject(this);
        direct_handle_PropertyCell(
            GlobalDictionary::CellAt(
                JSGlobalObject::global_dictionary(holder.op_arrow().op_arrow().op_arrow(), kAcquireLoad).op_arrow(),
                Self::dictionary_entry(this),
            ),
            (*this).isolate_,
        )
    }

    pub unsafe fn GetAccessors(this: *const Self) -> DirectHandle_Object {
        Self::FetchValue(this, AllowAllocation::new(true))
    }

    pub unsafe fn GetStringPropertyValue(this: *const Self, allow_allocation: AllowAllocation) -> Handle_Object {
        if Self::IsElement(this) {
            let string =
                Cast_String__JSAny_DirectHandle((*this).lookup_start_object_, SourceLocation::CurrentIfDebug());
            return Handle_Object::new_String_(FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                String_::Get(
                    String_::Flatten_String__DirectHandle((*this).isolate_, string, allocation_type::kYoung)
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    (*this).index_ as u32,
                ),
            ));
        }
        let length = String_::length(
            Cast_String__JSAny_Tagged((*this).lookup_start_object_.op_deref(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        Handle_Object::new_Smi(handle_Smi(Smi::FromInt(length as i32), (*this).isolate_))
    }

    pub unsafe fn GetDataValue(this: *const Self, allow_allocation: AllowAllocation) -> Handle_Object {
        indirect_handle_Object_Isolate_ptr(Self::FetchValue(this, allow_allocation), (*this).isolate_)
    }

    pub unsafe fn WriteDataValue(this: *mut Self, value: DirectHandle_Object, initializing_store: bool) {
        let holder = Self::GetHolder_JSReceiver(this);
        if Self::IsElement_Tagged_JSReceiver(this, holder.op_deref()) {
            let object = Cast_JSObject_JSReceiver_DirectHandle(holder, SourceLocation::CurrentIfDebug());
            let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
            ((**(accessor as *const *const ElementsAccessor_vtable)).Set)(
                accessor,
                rt::same_bytes(object),
                rt::same_bytes((*this).number_),
                rt::same_bytes(value.op_deref()),
            );
        } else if JSReceiver::HasFastProperties(holder.op_arrow().op_arrow().op_arrow()) {
            if (*this).property_details_.location() == property_location::kField {
                JSObject::WriteToField(
                    Cast_JSObject_JSReceiver_Tagged(holder.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    Self::descriptor_number(this),
                    (*this).property_details_,
                    value.op_deref(),
                );
            }
        } else if !IsJSGlobalObject_Tagged_HeapObject(holder.op_deref().base) {
            let dictionary = JSReceiver::property_dictionary(holder.op_arrow().op_arrow().op_arrow());
            Dictionary_NameDictionary_67b6::ValueAtPut(
                &raw mut (*dictionary.op_arrow()).base.base,
                Self::dictionary_entry(this),
                value.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn SkipInterceptor_0(this: *mut Self, holder: Tagged_JSObject) -> bool {
        let info = Self::GetInterceptor_0(this, holder);
        if IsSymbol_Tagged_HeapObject((*this).name_.op_deref().base)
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

    pub unsafe fn SkipInterceptor_1(this: *mut Self, holder: Tagged_JSObject) -> bool {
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
    pub unsafe fn NextHolder(this: *mut Self, map: Tagged_Map) -> Tagged_JSReceiver {
        if Map::prototype(map.op_arrow())
            .base
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).null_value().base.base.base)
        {
            return Tagged_JSReceiver::new();
        }
        let check_prototype_chain: bool = Self::check_prototype_chain(this)
            || (*this).interceptor_state_ == lookup_iterator_interceptor_state::kSkipNonMaskingOwnProperty;
        if !check_prototype_chain && !IsJSGlobalProxyMap(map) {
            return Tagged_JSReceiver::new();
        }
        Cast_JSReceiver_JSPrototype_Tagged(Map::prototype(map.op_arrow()), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn NotFound_Tagged_JSReceiver(this: *const Self, holder: Tagged_JSReceiver) -> LookupIterator_State {
        if !IsJSTypedArray_Tagged_HeapObject(holder.base) {
            return Self::NOT_FOUND;
        }
        if Self::IsElement(this) {
            return Self::TYPED_ARRAY_INDEX_NOT_FOUND;
        }
        if !IsString_Tagged_HeapObject((*this).name_.op_deref().base) {
            return Self::NOT_FOUND;
        }
        if IsSpecialIndex(Cast_String__Name_Tagged((*this).name_.op_deref(), SourceLocation::CurrentIfDebug())) {
            Self::TYPED_ARRAY_INDEX_NOT_FOUND
        } else {
            Self::NOT_FOUND
        }
    }
}

pub unsafe fn HasInterceptor_0(map: Tagged_Map, index: usize) -> bool { Map::has_named_interceptor(map.op_arrow()) }

pub unsafe fn HasInterceptor_1(map: Tagged_Map, index: usize) -> bool {
    if index > JSObject::kMaxElementIndex as usize {
        return Map::has_named_interceptor(map.op_arrow());
    }
    Map::has_indexed_interceptor(map.op_arrow())
}

impl LookupIterator {
    pub unsafe fn LookupInSpecialHolder_0(
        this: *mut Self,
        map: Tagged_Map,
        holder: Tagged_JSReceiver,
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
                                if !Name::IsAnyPrivate((*this).name_.op_arrow().op_arrow().op_arrow()) {
                                    return Self::JSPROXY;
                                }
                            }
                            if IsJSModuleNamespaceMap(map) {
                                if !Name::IsAnyPrivate((*this).name_.op_arrow().op_arrow().op_arrow()) {
                                    return Self::MODULE_NAMESPACE;
                                }
                            }
                            if IsAnyWasmObjectMap(map) {
                                return Self::WASM_OBJECT;
                            }
                            if Map::is_access_check_needed(map.op_arrow()) {
                                if !Name::IsPrivateInternal((*this).name_.op_arrow().op_arrow().op_arrow()) {
                                    return Self::ACCESS_CHECK;
                                }
                            }
                        }
                        if Self::check_interceptor(this)
                            && HasInterceptor_0(map, (*this).index_)
                            && !Self::SkipInterceptor_0(
                                this,
                                Cast_JSObject_JSReceiver_Tagged(holder, SourceLocation::CurrentIfDebug()),
                            )
                        {
                            if !Name::IsAnyPrivate((*this).name_.op_arrow().op_arrow().op_arrow()) {
                                return Self::INTERCEPTOR;
                            }
                        }
                    }
                    if IsJSGlobalObjectMap(map) && !Self::is_js_array_element(this, false) {
                        let dict = JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSReceiver_Tagged(holder, SourceLocation::CurrentIfDebug()).op_arrow(),
                            kAcquireLoad,
                        );
                        (*this).number_ = HashTable_GlobalDictionary_a754::FindEntry_Isolate(
                            &raw mut (*dict.op_arrow()).base.base.base,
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
        map: Tagged_Map,
        holder: Tagged_JSReceiver,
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
                                Cast_JSObject_JSReceiver_Tagged(holder, SourceLocation::CurrentIfDebug()),
                            )
                        {
                            return Self::INTERCEPTOR;
                        }
                    }
                    if IsJSGlobalObjectMap(map) && !Self::is_js_array_element(this, true) {
                        let dict = JSGlobalObject::global_dictionary(
                            Cast_JSGlobalObject_JSReceiver_Tagged(holder, SourceLocation::CurrentIfDebug()).op_arrow(),
                            kAcquireLoad,
                        );
                        (*this).number_ = HashTable_GlobalDictionary_a754::FindEntry_Isolate(
                            &raw mut (*dict.op_arrow()).base.base.base,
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
        map: Tagged_Map,
        holder: Tagged_JSReceiver,
    ) -> LookupIterator_State {
        if !Map::is_dictionary_map(map.op_arrow()) {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            (*this).number_ = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                (*this).isolate_,
                (*this).name_.op_deref(),
                map,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ = DescriptorArray::GetDetails(descriptors.op_arrow(), (*this).number_);
        } else {
            let dict = JSReceiver::property_dictionary(holder.op_arrow());
            (*this).number_ = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*dict.op_arrow()).base.base.base,
                Self::isolate(this),
                (*this).name_,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ =
                Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dict.op_arrow()).base.base, (*this).number_);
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
        map: Tagged_Map,
        holder: Tagged_JSReceiver,
    ) -> LookupIterator_State {
        if Self::IsElement_Tagged_JSReceiver(this, holder) {
            let js_object = Cast_JSObject_JSReceiver_Tagged(holder, SourceLocation::CurrentIfDebug());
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
                (*this).name_.op_deref(),
                map,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ = DescriptorArray::GetDetails(descriptors.op_arrow(), (*this).number_);
        } else {
            let dict = JSReceiver::property_dictionary(holder.op_arrow());
            (*this).number_ = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*dict.op_arrow()).base.base.base,
                Self::isolate(this),
                (*this).name_,
            );
            if (*this).number_.is_not_found() {
                return Self::NotFound_Tagged_JSReceiver(this, holder);
            }
            (*this).property_details_ =
                Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dict.op_arrow()).base.base, (*this).number_);
        }
        (*this).has_property_ = true;
        match (*this).property_details_.kind() {
            property_kind::kData => return Self::DATA,
            property_kind::kAccessor => return Self::ACCESSOR,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // This is a specialization of function LookupInRegularHolder above
    // which is tailored to test whether an object has an internal marker
    // property.
    // static
    pub unsafe fn HasInternalMarkerProperty(
        isolate: *mut Isolate,
        holder: Tagged_JSReceiver,
        marker: DirectHandle_Symbol,
    ) -> bool {
        let map = HeapObject::map(holder.op_arrow() as *const HeapObject);
        if Map::is_dictionary_map(map.op_arrow()) {
            let dict = JSReceiver::property_dictionary(holder.op_arrow());
            let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                &raw mut (*dict.op_arrow()).base.base.base,
                isolate,
                DirectHandle_Name::new_Symbol_DirectHandle_Symbol(marker),
            );
            entry.is_found()
        } else {
            let descriptors = Map::instance_descriptors(map.op_arrow());
            let entry = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                isolate,
                Tagged_Name::new_Symbol(marker.op_deref()),
                map,
            );
            entry.is_found()
        }
    }

    pub unsafe fn GetInterceptorForFailedAccessCheck(this: *const Self) -> DirectHandle_InterceptorInfo {
        // Skip the interceptors for private
        if Self::IsAnyPrivateName(this) {
            return DirectHandle_InterceptorInfo::new();
        }
        let access_check_info = AccessCheckInfo::Get(
            (*this).isolate_,
            Cast_JSObject_JSReceiver_DirectHandle((*this).holder_, SourceLocation::CurrentIfDebug()),
        );
        if !access_check_info.base.is_null() {
            let interceptor = (if Self::is_js_array_element(this, Self::IsElement(this)) {
                AccessCheckInfo::indexed_interceptor(access_check_info.op_arrow())
            } else {
                AccessCheckInfo::named_interceptor(access_check_info.op_arrow())
            })
            .base;
            if interceptor.base.op_ne_1_usize(Tagged_Object::new().base) {
                return direct_handle_InterceptorInfo(
                    Cast_InterceptorInfo_Object_Tagged(interceptor, SourceLocation::CurrentIfDebug()),
                    (*this).isolate_,
                );
            }
        }
        DirectHandle_InterceptorInfo::new()
    }

    pub unsafe fn TryLookupCachedProperty_DirectHandle_AccessorPair(
        this: *mut Self,
        accessor: DirectHandle_AccessorPair,
    ) -> bool {
        Self::LookupCachedProperty(this, accessor)
    }

    pub unsafe fn TryLookupCachedProperty(this: *mut Self) -> bool {
        if Self::state(this) as i32 != Self::ACCESSOR as i32 {
            return false;
        }
        let accessor_pair = Self::GetAccessors(this);
        IsAccessorPair(accessor_pair.op_deref())
            && Self::LookupCachedProperty(
                this,
                Cast_AccessorPair_Object_DirectHandle(accessor_pair, SourceLocation::CurrentIfDebug()),
            )
    }

    pub unsafe fn LookupCachedProperty(this: *mut Self, accessor_pair: DirectHandle_AccessorPair) -> bool {
        if !Self::HolderIsReceiverOrHiddenPrototype(this) {
            return false;
        }
        if !(*this).lookup_start_object_.is_identical_to_JSAny((*this).receiver_)
            && !(*this).lookup_start_object_.is_identical_to_JSReceiver((*this).holder_)
        {
            return false;
        }
        let getter = AccessorPair::getter(accessor_pair.op_arrow().op_arrow().op_arrow());
        let mut maybe_name = FunctionTemplateInfo::TryGetCachedPropertyName(Self::isolate(this), getter);
        if !maybe_name.base.base.base.base.base.has_value() {
            return false;
        }
        if IsJSFunction(getter) {
            // If the getter was a JSFunction there's no guarantee that the holder
            // actually has a property with the cached name. In that case look it up to
            // make sure.
            let mut it = rt::room!(Self);
            Self::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                &raw mut it,
                (*this).isolate_,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver((*this).holder_),
                direct_handle_Name(*optional_Tagged_Name::value(&raw mut maybe_name), (*this).isolate_),
                Self::DEFAULT,
            );
            if Self::state(&raw const it) as i32 != Self::DATA as i32 {
                return false;
            }
            (*this).name_ = Self::name(&raw const it);
        } else {
            (*this).name_ = direct_handle_Name(*optional_Tagged_Name::value(&raw mut maybe_name), (*this).isolate_);
        }
        // We have found a cached property! Modify the iterator accordingly.
        Self::Restart(this);
        let _cmp = base_CmpEQImpl_State_State_State_State_424_ec6b3(Self::state(this), Self::DATA);
        rt::check!(_cmp, V8_Fatal, c"state() == LookupIterator::DATA");
        true
    }
}

impl ConcurrentLookupIterator {
    // static
    pub unsafe fn TryGetOwnCowElement(
        isolate: *mut Isolate,
        array_elements: Tagged_FixedArray,
        elements_kind: ElementsKind,
        array_length: i32,
        index: usize,
    ) -> optional_Tagged_Object {
        let _cmp = CmpEQImpl_Tagged_Map_ref_d225(
            HeapObject::map(&raw const (*array_elements.op_arrow()).base.base.base),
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
            return optional_Tagged_Object::new();
        }
        if index
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*array_elements.op_arrow()).base.base,
            )) as usize
        {
            return optional_Tagged_Object::new();
        }
        let result = TaggedArrayBase_FixedArray_Object::get(
            array_elements.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
        if result.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base) {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(result)
    }

    // static
    pub unsafe fn TryGetOwnConstantElement(
        result_out: *mut Tagged_Object,
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        holder: Tagged_JSObject,
        elements: Tagged_FixedArrayBase,
        elements_kind: ElementsKind,
        index: usize,
    ) -> ConcurrentLookupIterator_Result_ {
        if IsFrozenElementsKind(elements_kind) {
            if !IsFixedArray_Tagged_HeapObject(elements.base) {
                return Self::kGaveUp;
            }
            let elements_fixed_array =
                Cast_FixedArray_FixedArrayBase_Tagged(elements, SourceLocation::CurrentIfDebug());
            if index
                >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*elements_fixed_array.op_arrow()).base.base,
                )) as usize
            {
                return Self::kGaveUp;
            }
            let result = TaggedArrayBase_FixedArray_Object::get(
                elements_fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                index as u32,
            );
            if IsHoleyElementsKindForRead(elements_kind)
                && result.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base)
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
            let js_value = Cast_ba99(holder, SourceLocation::CurrentIfDebug());
            let wrapped_string = Cast_String__JSAny_Tagged(
                JSPrimitiveWrapper::value(js_value.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            Self::TryGetOwnChar(result_out as *mut Tagged_String_, isolate, local_isolate, wrapped_string, index)
        } else {
            Self::kGaveUp
        }
    }

    // static
    pub unsafe fn TryGetOwnChar(
        result_out: *mut Tagged_String_,
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        string: Tagged_String_,
        index: usize,
    ) -> ConcurrentLookupIterator_Result_ {
        // The access guard below protects string accesses related to internalized
        // strings.
        // TODO(jgruber): Support other string kinds.
        let string_map = HeapObject::map_AcquireLoadTag(&raw const (*string.op_arrow()).base.base.base, kAcquireLoad);
        let type_ = Map::instance_type(string_map.op_arrow());
        if !(IsInternalizedString_InstanceType(type_) || IsThinString_InstanceType(type_)) {
            return Self::kGaveUp;
        }
        let length = String_::length(string.op_arrow());
        if index >= length as usize {
            return Self::kGaveUp;
        }
        let mut charcode: u16 = 0;
        {
            let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, local_isolate);
            let _access_guard = rt::guard(&raw mut access_guard);
            charcode = String_::Get_SharedStringAccessGuardIfNeeded_ref(
                string.op_arrow(),
                index as u32,
                &raw const access_guard,
            );
        }
        if charcode > Latin1::kMaxChar {
            return Self::kGaveUp;
        }
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let value = Tagged_String_::new_ReadOnly_String_(roots.single_character_string(charcode as i32));
        *result_out = value;
        Self::kPresent
    }

    // static
    pub unsafe fn TryGetPropertyCell(
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        holder: DirectHandle_JSGlobalObject,
        name: DirectHandle_Name,
        search_cached_property: ConcurrentLookupIterator_SearchCachedProperty,
    ) -> optional_Tagged_PropertyCell {
        let holder_map =
            HeapObject::map(&raw const (*holder.op_arrow().op_arrow().op_arrow()).base.base.base.base.base);
        if Map::is_access_check_needed(holder_map.op_arrow()) {
            return optional_Tagged_PropertyCell::new();
        }
        if Map::has_named_interceptor(holder_map.op_arrow()) {
            return optional_Tagged_PropertyCell::new();
        }
        let dict = JSGlobalObject::global_dictionary(holder.op_arrow().op_arrow().op_arrow(), kAcquireLoad);
        let mut maybe_cell = GlobalDictionary::TryFindPropertyCellForConcurrentLookupIterator(
            dict.op_arrow(),
            isolate,
            name,
            kRelaxedLoad,
        );
        if !maybe_cell.base.base.base.base.base.has_value() {
            return optional_Tagged_PropertyCell::new();
        }
        let mut cell = *optional_Tagged_PropertyCell::value(&raw mut maybe_cell);
        if PropertyCell::property_details_AcquireLoadTag(cell.op_arrow(), kAcquireLoad).kind()
            == property_kind::kAccessor
        {
            if search_cached_property == concurrent_lookup_iterator_search_cached_property::kNo {
                return optional_Tagged_PropertyCell::new();
            }
            let maybe_accessor_pair = PropertyCell::value_AcquireLoadTag(cell.op_arrow(), kAcquireLoad);
            if !IsAccessorPair(maybe_accessor_pair) {
                return optional_Tagged_PropertyCell::new();
            }
            let mut maybe_cached_property_name = FunctionTemplateInfo::TryGetCachedPropertyName(
                isolate,
                AccessorPair::getter_AcquireLoadTag(
                    Cast_AccessorPair_Object_Tagged(maybe_accessor_pair, SourceLocation::CurrentIfDebug()).op_arrow(),
                    kAcquireLoad,
                ),
            );
            if !maybe_cached_property_name.base.base.base.base.base.has_value() {
                return optional_Tagged_PropertyCell::new();
            }
            maybe_cell = GlobalDictionary::TryFindPropertyCellForConcurrentLookupIterator(
                dict.op_arrow(),
                isolate,
                direct_handle_Name_LocalIsolate_ptr(
                    *optional_Tagged_Name::op_deref(&raw mut maybe_cached_property_name),
                    local_isolate,
                ),
                kRelaxedLoad,
            );
            if !maybe_cell.base.base.base.base.base.has_value() {
                return optional_Tagged_PropertyCell::new();
            }
            cell = *optional_Tagged_PropertyCell::value(&raw mut maybe_cell);
            if PropertyCell::property_details_AcquireLoadTag(cell.op_arrow(), kAcquireLoad).kind()
                != property_kind::kData
            {
                return optional_Tagged_PropertyCell::new();
            }
        }
        optional_Tagged_PropertyCell::new_Tagged_PropertyCell_0(cell)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyKey {
    pub name_: DirectHandle_Name,
    pub index_: usize,
}

impl PropertyKey {
    #[inline]
    pub unsafe fn name(self) -> DirectHandle_Name { self.name_ }

    #[inline]
    pub unsafe fn index(self) -> usize { self.index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupIterator {
    // If configuration_ becomes mutable, update
    // HolderIsReceiverOrHiddenPrototype.
    pub configuration_: LookupIterator_Configuration,
    pub state_: LookupIterator_State,
    pub has_property_: bool,
    pub interceptor_state_: LookupIterator_InterceptorState,
    pub property_details_: PropertyDetails,
    pub isolate_: *mut Isolate,
    pub name_: DirectHandle_Name,
    pub transition_: DirectHandle_Union_Map_PropertyCell,
    pub receiver_: DirectHandle_JSAny,
    pub holder_: DirectHandle_JSReceiver,
    pub lookup_start_object_: DirectHandle_JSAny,
    pub index_: usize,
    pub number_: InternalIndex,
}

pub type LookupIterator_Configuration = u32;
impl LookupIterator {
    pub const kInterceptor: LookupIterator_Configuration = 1 << 0;
    pub const kPrototypeChain: LookupIterator_Configuration = 1 << 1;
    pub const OWN_SKIP_INTERCEPTOR: LookupIterator_Configuration = 0;
    pub const OWN: LookupIterator_Configuration = LookupIterator::kInterceptor;
    pub const PROTOTYPE_CHAIN_SKIP_INTERCEPTOR: LookupIterator_Configuration = LookupIterator::kPrototypeChain;
    pub const PROTOTYPE_CHAIN: LookupIterator_Configuration =
        LookupIterator::kPrototypeChain | LookupIterator::kInterceptor;
    pub const DEFAULT: LookupIterator_Configuration = LookupIterator::PROTOTYPE_CHAIN;
}

pub type LookupIterator_State = u32;
impl LookupIterator {
    pub const NOT_FOUND: LookupIterator_State = 0;
    pub const STRING_LOOKUP_START_OBJECT: LookupIterator_State = 1;
    pub const TYPED_ARRAY_INDEX_NOT_FOUND: LookupIterator_State = 2;
    pub const ACCESS_CHECK: LookupIterator_State = 3;
    pub const INTERCEPTOR: LookupIterator_State = 4;
    pub const JSPROXY: LookupIterator_State = 5;
    pub const ACCESSOR: LookupIterator_State = 6;
    pub const DATA: LookupIterator_State = 7;
    pub const WASM_OBJECT: LookupIterator_State = 8;
    pub const MODULE_NAMESPACE: LookupIterator_State = 9;
    pub const TRANSITION: LookupIterator_State = 10;
    pub const BEFORE_PROPERTY: LookupIterator_State = LookupIterator::INTERCEPTOR;

    #[inline]
    pub unsafe fn Restart(this: *mut Self) {
        let state: LookupIterator_InterceptorState = lookup_iterator_interceptor_state::kUninitialized;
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

    // Returns true if this LookupIterator has an index in the range
    // [0, size_t::max).
    #[inline]
    pub unsafe fn IsElement(this: *const Self) -> bool { (*this).index_ != Self::kInvalidIndex }

    #[inline]
    pub unsafe fn IsFound(this: *const Self) -> bool { (*this).state_ as i32 != Self::NOT_FOUND as i32 }

    #[inline]
    pub unsafe fn NotFound(this: *mut Self) {
        (*this).has_property_ = false;
        (*this).state_ = Self::NOT_FOUND;
    }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline]
    pub unsafe fn GetReceiver(this: *const Self) -> DirectHandle_JSAny { (*this).receiver_ }

    #[inline]
    pub unsafe fn lookup_start_object(this: *const Self) -> DirectHandle_JSAny { (*this).lookup_start_object_ }

    #[inline]
    pub unsafe fn check_prototype_chain(this: *const Self) -> bool {
        ((*this).configuration_ as i32 & Self::kPrototypeChain as i32) != 0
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
        map: Tagged_Map,
        holder: Tagged_JSReceiver,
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
        map: Tagged_Map,
        holder: Tagged_JSReceiver,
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
    pub unsafe fn check_interceptor(this: *const Self) -> bool {
        ((*this).configuration_ as i32 & Self::kInterceptor as i32) != 0
    }
}

// Similar to the LookupIterator, but for concurrent accesses from a background
// thread.
//
// Note: This is a work in progress, intended to bundle code related to
// concurrent lookups here. In its current state, the class is obviously not an
// 'iterator'. Still, keeping the name for now, with the intent to clarify
// names and implementation once we've gotten some experience with more
// involved logic.
// TODO(jgruber, v8:7790): Consider using a LookupIterator-style interface.
// TODO(jgruber, v8:7790): Consider merging back into the LookupIterator once
// functionality and constraints are better known.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentLookupIterator {
    pub _empty: u8,
}

// Tri-state to distinguish between 'not-present' and 'who-knows' failures.
pub type ConcurrentLookupIterator_Result_ = u32;
impl ConcurrentLookupIterator {
    pub const kPresent: ConcurrentLookupIterator_Result_ = 0;
    pub const kNotPresent: ConcurrentLookupIterator_Result_ = 1;
    pub const kGaveUp: ConcurrentLookupIterator_Result_ = 2;
}

pub type ConcurrentLookupIterator_SearchCachedProperty = i32;
pub mod concurrent_lookup_iterator_search_cached_property {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}
