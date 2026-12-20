// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-literals.cc

use crate::instance_types;
use crate::include::v8_maybe::{Just_ShouldThrow_148, Nothing_ShouldThrow, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::ast::ast::{AggregateLiteral, ObjectLiteral};
use crate::src::base::bounds::IsInRange_i32_i32;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::small_vector::SmallVector_Handle_Object_4;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AllocationType, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kMaxUInt16, kReleaseStore,
    new_js_object_type, store_origin,
};
use crate::src::copies::base::flags::base_Flags_Flag_u32_bca5a;
use crate::src::copies::base::logging::{CmpLTImpl_09e0, CmpLTImpl_i32_u32};
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_30d8, DirectHandle_AccessorInfo, DirectHandle_AllocationSite,
    DirectHandle_ArrayBoilerplateDescription, DirectHandle_ClosureFeedbackCellArray, DirectHandle_Context,
    DirectHandle_DescriptorArray, DirectHandle_FeedbackCell, DirectHandle_FeedbackVector, DirectHandle_FixedArray,
    DirectHandle_FixedArrayBase, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSObject,
    DirectHandle_JSRegExp, DirectHandle_Map, DirectHandle_Name, DirectHandle_NameDictionary,
    DirectHandle_NativeContext, DirectHandle_NumberDictionary, DirectHandle_Object,
    DirectHandle_ObjectBoilerplateDescription, DirectHandle_RegExpData, DirectHandle_SharedFunctionInfo,
    DirectHandle_String_, HandleScope, Handle_AllocationSite, Handle_ArrayBoilerplateDescription,
    Handle_FixedArrayBase, Handle_HeapObject, Handle_InternalizedString, Handle_JSObject, Handle_Object,
    Handle_ObjectBoilerplateDescription, Handle_d16d, direct_handle_Map, direct_handle_Object,
    handle_InternalizedString,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_FixedArrayBase, MaybeDirectHandle_JSObject,
    MaybeDirectHandle_Object, MaybeHandle_JSObject, kNullMaybeHandle,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::allocation_site_scopes::{AllocationSiteContext, AllocationSiteUsageContext};
use crate::src::objects::casting::{
    Cast_068c, Cast_32c9, Cast_4329, Cast_8210, Cast_9938, Cast_AllocationSite_Object_Handle,
    Cast_FeedbackVector_HeapObject_Handle, Cast_FixedArray_FixedArrayBase_Handle,
    Cast_FixedArray_FixedArrayBase_Tagged, Cast_FixedDoubleArray_19de, Cast_HeapNumber_Object_Tagged,
    Cast_JSAny_Object_DirectHandle, Cast_JSFunction_JSAny_DirectHandle, Cast_JSObject_Object_Tagged,
    Cast_Name_Object_DirectHandle, Cast_NumberDictionary_015a, Cast_Object_MaybeObject_Tagged,
    Cast_String__Object_DirectHandle, Cast_e84f, TryCast_0db3, TryCast_148a, TryCast_4502, TryCast_55aa,
    TryCast_HeapObject_Object_DirectHandle, TryCast_HeapObject_Object_Handle, TryCast_JSObject_Object_DirectHandle,
    TryCast_d742,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6, Dictionary_NumberDictionary_34b2,
    NumberDictionary,
};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, DICTIONARY_ELEMENTS, ElementsKind, FAST_SLOPPY_ARGUMENTS_ELEMENTS,
    FAST_STRING_WRAPPER_ELEMENTS, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, HOLEY_DOUBLE_ELEMENTS,
    HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS,
    INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, IsDoubleElementsKind, NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS,
    PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS, PACKED_SEALED_ELEMENTS,
    PACKED_SMI_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS,
    RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS,
    RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
    RAB_GSAB_UINT8_ELEMENTS, SLOW_SLOPPY_ARGUMENTS_ELEMENTS, SLOW_STRING_WRAPPER_ELEMENTS, UINT16_ELEMENTS,
    UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS, WASM_ARRAY_ELEMENTS,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_ebc1};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTableBase, HashTable_NameDictionary_bcd9, HashTable_NumberDictionary_b611};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsArrayBoilerplateDescription, IsArrayBoilerplateDescription_Tagged_HeapObject,
    IsFeedbackVector_Tagged_HeapObject, IsInternalizedString, IsJSArray_Tagged_HeapObject, IsJSFunction, IsJSObject,
    IsName, IsObjectBoilerplateDescription, IsObjectBoilerplateDescription_Tagged_HeapObject, IsSharedFunctionInfo,
    IsUninitializedHeapNumber,
};
use crate::src::objects::instance_type::IsJSTypedArrayMap;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_data_object_builder::JSDataObjectBuilder;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{IsCustomElementsReceiverMap, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsAnyHole_Tagged_HeapObject, IsNull, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::{NONE, PropertyDetails, property_constness, property_kind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_PrototypeSharedClosureInfo,
    Tagged_Union_Smi_AllocationSite,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{FeedbackSlot, PrintF};

pub unsafe fn IsUninitializedLiteralSite(literal_site: Tagged_Object) -> bool {
    literal_site.base.op_eq_1_usize(Smi::zero().base)
}

pub unsafe fn HasBoilerplate(literal_site: DirectHandle_Object) -> bool {
    !IsSmi_Tagged_Object(literal_site.op_deref())
}

pub unsafe fn PreInitializeLiteralSite(vector: DirectHandle_FeedbackVector, slot: FeedbackSlot) {
    FeedbackVector::SynchronizedSet(
        vector.op_arrow().op_arrow().op_arrow(),
        slot,
        Tagged_MaybeObject::new_Smi(Smi::FromInt(1)),
        UPDATE_WRITE_BARRIER,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWalkVisitor_AllocationSiteCreationContext {
    pub site_context_: *mut AllocationSiteCreationContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWalkVisitor_AllocationSiteUsageContext {
    pub site_context_: *mut AllocationSiteUsageContext,
}

impl JSObjectWalkVisitor_AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn new(site_context: *mut AllocationSiteCreationContext) -> Self { Self { site_context_: site_context } }
}

impl JSObjectWalkVisitor_AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn new(site_context: *mut AllocationSiteUsageContext) -> Self { Self { site_context_: site_context } }
}

impl JSObjectWalkVisitor_AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn VisitElementOrProperty(
        this: *mut Self,
        object: DirectHandle_JSObject,
        value: Handle_JSObject,
    ) -> MaybeHandle_JSObject {
        // Dont create allocation sites for nested object literals
        if !IsJSArray_Tagged_HeapObject(value.op_deref().base) {
            return Self::StructureWalk(this, value);
        }
        let current_site = DirectHandle_AllocationSite::new_AllocationSite(
            AllocationSiteCreationContext::EnterNewScope(Self::site_context(this)),
        );
        let copy_of_value = Self::StructureWalk(this, value);
        AllocationSiteCreationContext::ExitScope(
            Self::site_context(this),
            current_site,
            DirectHandle_JSObject::new_JSObject(value),
        );
        copy_of_value
    }
}

impl JSObjectWalkVisitor_AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn VisitElementOrProperty(
        this: *mut Self,
        object: DirectHandle_JSObject,
        value: Handle_JSObject,
    ) -> MaybeHandle_JSObject {
        // Dont create allocation sites for nested object literals
        if !IsJSArray_Tagged_HeapObject(value.op_deref().base) {
            return Self::StructureWalk(this, value);
        }
        let current_site = DirectHandle_AllocationSite::new_AllocationSite(AllocationSiteUsageContext::EnterNewScope(
            Self::site_context(this),
        ));
        let copy_of_value = Self::StructureWalk(this, value);
        copy_of_value
    }
}

impl JSObjectWalkVisitor_AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn site_context(this: *mut Self) -> *mut AllocationSiteCreationContext { (*this).site_context_ }
}

impl JSObjectWalkVisitor_AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn site_context(this: *mut Self) -> *mut AllocationSiteUsageContext { (*this).site_context_ }
}

impl JSObjectWalkVisitor_AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate {
        AllocationSiteContext::isolate(Self::site_context(this) as *mut AllocationSiteContext)
    }
}

impl JSObjectWalkVisitor_AllocationSiteUsageContext {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate {
        AllocationSiteContext::isolate(Self::site_context(this) as *mut AllocationSiteContext)
    }
}

impl JSObjectWalkVisitor_AllocationSiteCreationContext {
    pub unsafe fn StructureWalk(this: *mut Self, object: Handle_JSObject) -> MaybeHandle_JSObject {
        let isolate = Self::isolate(this);
        let copying: bool = AllocationSiteCreationContext::kCopying;
        let check = StackLimitCheck::new(isolate);
        if check.HasOverflowed() {
            Isolate::StackOverflow(isolate);
            return MaybeHandle_JSObject::new();
        }
        if Map::is_deprecated(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()) {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::boilerplate_migration_access(isolate)));
            JSObject::MigrateInstance(isolate, DirectHandle_JSObject::new_JSObject(object));
        }
        let mut copy = Handle_JSObject::new();
        copy = object;
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !IsJSArray_Tagged_HeapObject(copy.op_deref().base) {
            if JSReceiver::HasFastProperties(copy.op_arrow().op_arrow() as *const JSReceiver) {
                let descriptors = DirectHandle_DescriptorArray::new(
                    Map::instance_descriptors(
                        HeapObject::map(&raw const (*copy.op_arrow().op_arrow()).base.base).op_arrow(),
                    ),
                    isolate,
                );
                let mut range_1 = Map::IterateOwnDescriptors(
                    HeapObject::map(&raw const (*copy.op_arrow().op_arrow()).base.base).op_arrow(),
                );
                let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                let end_1 = InternalIndex_Range::end(&raw mut range_1);
                while begin_1.op_ne(end_1) {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), i);
                    let index = FieldIndex::ForDetails(
                        HeapObject::map(&raw const (*copy.op_arrow().op_arrow()).base.base),
                        details,
                    );
                    let raw = JSObject::RawFastPropertyAt(copy.op_arrow().op_arrow(), index).base;
                    if IsJSObject(raw) {
                        let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                            Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                        if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                            .To_JSObject(&raw mut value)
                        {
                            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            JSObject::FastPropertyAtPut(
                                copy.op_arrow().op_arrow(),
                                index,
                                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                                UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().IsDouble() {
                        let mut value = Handle_d16d::new();
                        if IsUninitializedHeapNumber(raw) {
                            value = Handle_d16d::new_UninitializedHeapNumber(
                                FactoryBase_Factory::NewUninitializedHeapNumber_0(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                                ),
                            );
                        } else {
                            let bits = HeapNumber::value_as_bits(
                                Cast_HeapNumber_Object_Tagged(raw, SourceLocation::CurrentIfDebug()).op_arrow(),
                            );
                            value = Handle_d16d::new_HeapNumber(FactoryBase_Factory::NewHeapNumberFromBits_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                bits,
                            ));
                        }
                        JSObject::FastPropertyAtPut(
                            copy.op_arrow().op_arrow(),
                            index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                    InternalIndex::op_inc(&raw mut begin_1);
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by DeepWalk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::MigrateInstance.
                let dict = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                    JSReceiver::property_dictionary(copy.op_arrow().op_arrow() as *const JSReceiver),
                    isolate,
                );
                let key_indices = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, dict);
                let key_indices_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*key_indices.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                for i in 0..key_indices_len {
                    let key_index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        key_indices.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    )) as usize);
                    let raw = Dictionary_NameDictionary_67b6::ValueAt(
                        &raw mut (*dict.op_arrow().op_arrow().op_arrow()).base.base,
                        key_index,
                    );
                    if !IsJSObject(raw) {
                        continue;
                    }
                    let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                        Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                    if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                        .To_JSObject(&raw mut value)
                    {
                        return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                    }
                    if copying {
                        Dictionary_NameDictionary_67b6::ValueAtPut(
                            &raw mut (*dict.op_arrow().op_arrow().op_arrow()).base.base,
                            key_index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                JSObject::elements(copy.op_arrow().op_arrow()).op_arrow(),
            )) == 0
            {
                return MaybeHandle_JSObject::new_JSObject(copy);
            }
        }
        // Deep copy own elements.
        match JSObject::GetElementsKind(copy.op_arrow().op_arrow()) {
            PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | HOLEY_ELEMENTS => {
                let elements = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                    Cast_FixedArray_FixedArrayBase_Tagged(
                        JSObject::elements(copy.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let elements_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*elements.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                if !HeapObject::map(&raw const (*elements.op_arrow().op_arrow().op_arrow()).base.base.base)
                    .base
                    .base
                    .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
                {
                    for i in 0..elements_len {
                        let raw = TaggedArrayBase_FixedArray_Object::get(
                            elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        );
                        if !IsJSObject(raw) {
                            continue;
                        }
                        let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                            Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                        if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                            .To_JSObject(&raw mut value)
                        {
                            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            TaggedArrayBase_FixedArray_Object::set(
                                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                                TaggedArrayBase_FixedArray_Object::kDefaultMode,
                            );
                        }
                    }
                }
            }
            DICTIONARY_ELEMENTS => {
                let element_dictionary = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
                    JSObject::element_dictionary(copy.op_arrow().op_arrow()),
                    isolate,
                );
                let mut range_2 = HashTableBase::IterateEntries(
                    &raw const (*element_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                );
                let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
                let end_2 = InternalIndex_Range::end(&raw mut range_2);
                while begin_2.op_ne(end_2) {
                    'next: {
                        let i = InternalIndex::op_deref(&raw mut begin_2);
                        let raw = Dictionary_NumberDictionary_34b2::ValueAt(
                            element_dictionary.op_arrow().op_arrow().op_arrow()
                                as *mut Dictionary_NumberDictionary_34b2,
                            i,
                        );
                        if !IsJSObject(raw) {
                            break 'next;
                        }
                        let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                            Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                        if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                            .To_JSObject(&raw mut value)
                        {
                            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            Dictionary_NumberDictionary_34b2::ValueAtPut(
                                element_dictionary.op_arrow().op_arrow().op_arrow()
                                    as *mut Dictionary_NumberDictionary_34b2,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                                UPDATE_WRITE_BARRIER,
                            );
                        }
                    }
                    InternalIndex::op_inc(&raw mut begin_2);
                }
            }
            FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            FAST_STRING_WRAPPER_ELEMENTS | SLOW_STRING_WRAPPER_ELEMENTS | WASM_ARRAY_ELEMENTS => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | BIGUINT64_ELEMENTS
            | BIGINT64_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS
            | FLOAT32_ELEMENTS
            | FLOAT64_ELEMENTS
            | FLOAT16_ELEMENTS
            | RAB_GSAB_UINT8_ELEMENTS
            | RAB_GSAB_INT8_ELEMENTS
            | RAB_GSAB_UINT16_ELEMENTS
            | RAB_GSAB_INT16_ELEMENTS
            | RAB_GSAB_UINT32_ELEMENTS
            | RAB_GSAB_INT32_ELEMENTS
            | RAB_GSAB_BIGUINT64_ELEMENTS
            | RAB_GSAB_BIGINT64_ELEMENTS
            | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | RAB_GSAB_FLOAT32_ELEMENTS
            | RAB_GSAB_FLOAT64_ELEMENTS
            | RAB_GSAB_FLOAT16_ELEMENTS => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS | PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS | NO_ELEMENTS => {
                // No contained objects, nothing to do.
            }
            _ => {}
        }
        MaybeHandle_JSObject::new_JSObject(copy)
    }
}

impl JSObjectWalkVisitor_AllocationSiteUsageContext {
    pub unsafe fn StructureWalk(this: *mut Self, object: Handle_JSObject) -> MaybeHandle_JSObject {
        let isolate = Self::isolate(this);
        let copying: bool = AllocationSiteUsageContext::kCopying;
        let check = StackLimitCheck::new(isolate);
        if check.HasOverflowed() {
            Isolate::StackOverflow(isolate);
            return MaybeHandle_JSObject::new();
        }
        if Map::is_deprecated(HeapObject::map(&raw const (*object.op_arrow().op_arrow()).base.base).op_arrow()) {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::boilerplate_migration_access(isolate)));
            JSObject::MigrateInstance(isolate, DirectHandle_JSObject::new_JSObject(object));
        }
        let mut copy = Handle_JSObject::new();
        let mut site_to_pass = DirectHandle_AllocationSite::new();
        if AllocationSiteUsageContext::ShouldTrackAllocationSite(
            Self::site_context(this),
            DirectHandle_JSObject::new_JSObject(object),
        ) {
            site_to_pass = AllocationSiteContext::current(Self::site_context(this) as *mut AllocationSiteContext);
        }
        copy = Factory::CopyJSObjectWithAllocationSite(
            Isolate::factory(isolate),
            DirectHandle_JSObject::new_JSObject(object),
            site_to_pass,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !IsJSArray_Tagged_HeapObject(copy.op_deref().base) {
            if JSReceiver::HasFastProperties(copy.op_arrow().op_arrow() as *const JSReceiver) {
                let descriptors = DirectHandle_DescriptorArray::new(
                    Map::instance_descriptors(
                        HeapObject::map(&raw const (*copy.op_arrow().op_arrow()).base.base).op_arrow(),
                    ),
                    isolate,
                );
                let mut range_1 = Map::IterateOwnDescriptors(
                    HeapObject::map(&raw const (*copy.op_arrow().op_arrow()).base.base).op_arrow(),
                );
                let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                let end_1 = InternalIndex_Range::end(&raw mut range_1);
                while begin_1.op_ne(end_1) {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), i);
                    let index = FieldIndex::ForDetails(
                        HeapObject::map(&raw const (*copy.op_arrow().op_arrow()).base.base),
                        details,
                    );
                    let raw = JSObject::RawFastPropertyAt(copy.op_arrow().op_arrow(), index).base;
                    if IsJSObject(raw) {
                        let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                            Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                        if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                            .To_JSObject(&raw mut value)
                        {
                            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            JSObject::FastPropertyAtPut(
                                copy.op_arrow().op_arrow(),
                                index,
                                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                                UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().IsDouble() {
                        let mut value = Handle_d16d::new();
                        if IsUninitializedHeapNumber(raw) {
                            value = Handle_d16d::new_UninitializedHeapNumber(
                                FactoryBase_Factory::NewUninitializedHeapNumber_0(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                                ),
                            );
                        } else {
                            let bits = HeapNumber::value_as_bits(
                                Cast_HeapNumber_Object_Tagged(raw, SourceLocation::CurrentIfDebug()).op_arrow(),
                            );
                            value = Handle_d16d::new_HeapNumber(FactoryBase_Factory::NewHeapNumberFromBits_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                bits,
                            ));
                        }
                        JSObject::FastPropertyAtPut(
                            copy.op_arrow().op_arrow(),
                            index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                    InternalIndex::op_inc(&raw mut begin_1);
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by DeepWalk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::MigrateInstance.
                let dict = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
                    JSReceiver::property_dictionary(copy.op_arrow().op_arrow() as *const JSReceiver),
                    isolate,
                );
                let key_indices = BaseNameDictionary_NameDictionary_b017::IterationIndices(isolate, dict);
                let key_indices_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*key_indices.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                for i in 0..key_indices_len {
                    let key_index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        key_indices.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    )) as usize);
                    let raw = Dictionary_NameDictionary_67b6::ValueAt(
                        &raw mut (*dict.op_arrow().op_arrow().op_arrow()).base.base,
                        key_index,
                    );
                    if !IsJSObject(raw) {
                        continue;
                    }
                    let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                        Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                    if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                        .To_JSObject(&raw mut value)
                    {
                        return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                    }
                    if copying {
                        Dictionary_NameDictionary_67b6::ValueAtPut(
                            &raw mut (*dict.op_arrow().op_arrow().op_arrow()).base.base,
                            key_index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                JSObject::elements(copy.op_arrow().op_arrow()).op_arrow(),
            )) == 0
            {
                return MaybeHandle_JSObject::new_JSObject(copy);
            }
        }
        // Deep copy own elements.
        match JSObject::GetElementsKind(copy.op_arrow().op_arrow()) {
            PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | HOLEY_ELEMENTS => {
                let elements = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                    Cast_FixedArray_FixedArrayBase_Tagged(
                        JSObject::elements(copy.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let elements_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*elements.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                if !HeapObject::map(&raw const (*elements.op_arrow().op_arrow().op_arrow()).base.base.base)
                    .base
                    .base
                    .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
                {
                    for i in 0..elements_len {
                        let raw = TaggedArrayBase_FixedArray_Object::get(
                            elements.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        );
                        if !IsJSObject(raw) {
                            continue;
                        }
                        let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                            Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                        if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                            .To_JSObject(&raw mut value)
                        {
                            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            TaggedArrayBase_FixedArray_Object::set(
                                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                                TaggedArrayBase_FixedArray_Object::kDefaultMode,
                            );
                        }
                    }
                }
            }
            DICTIONARY_ELEMENTS => {
                let element_dictionary = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
                    JSObject::element_dictionary(copy.op_arrow().op_arrow()),
                    isolate,
                );
                let mut range_2 = HashTableBase::IterateEntries(
                    &raw const (*element_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                );
                let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
                let end_2 = InternalIndex_Range::end(&raw mut range_2);
                while begin_2.op_ne(end_2) {
                    'next: {
                        let i = InternalIndex::op_deref(&raw mut begin_2);
                        let raw = Dictionary_NumberDictionary_34b2::ValueAt(
                            element_dictionary.op_arrow().op_arrow().op_arrow()
                                as *mut Dictionary_NumberDictionary_34b2,
                            i,
                        );
                        if !IsJSObject(raw) {
                            break 'next;
                        }
                        let mut value = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
                            Cast_JSObject_Object_Tagged(raw, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                        if !Self::VisitElementOrProperty(this, DirectHandle_JSObject::new_JSObject(copy), value)
                            .To_JSObject(&raw mut value)
                        {
                            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            Dictionary_NumberDictionary_34b2::ValueAtPut(
                                element_dictionary.op_arrow().op_arrow().op_arrow()
                                    as *mut Dictionary_NumberDictionary_34b2,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                                UPDATE_WRITE_BARRIER,
                            );
                        }
                    }
                    InternalIndex::op_inc(&raw mut begin_2);
                }
            }
            FAST_SLOPPY_ARGUMENTS_ELEMENTS | SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            FAST_STRING_WRAPPER_ELEMENTS | SLOW_STRING_WRAPPER_ELEMENTS | WASM_ARRAY_ELEMENTS => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | BIGUINT64_ELEMENTS
            | BIGINT64_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS
            | FLOAT32_ELEMENTS
            | FLOAT64_ELEMENTS
            | FLOAT16_ELEMENTS
            | RAB_GSAB_UINT8_ELEMENTS
            | RAB_GSAB_INT8_ELEMENTS
            | RAB_GSAB_UINT16_ELEMENTS
            | RAB_GSAB_INT16_ELEMENTS
            | RAB_GSAB_UINT32_ELEMENTS
            | RAB_GSAB_INT32_ELEMENTS
            | RAB_GSAB_BIGUINT64_ELEMENTS
            | RAB_GSAB_BIGINT64_ELEMENTS
            | RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | RAB_GSAB_FLOAT32_ELEMENTS
            | RAB_GSAB_FLOAT64_ELEMENTS
            | RAB_GSAB_FLOAT16_ELEMENTS => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS | PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS | NO_ELEMENTS => {
                // No contained objects, nothing to do.
            }
            _ => {}
        }
        MaybeHandle_JSObject::new_JSObject(copy)
    }
}

// AllocationSiteCreationContext aids in the creation of AllocationSites to
// accompany object literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCreationContext {
    pub base: AllocationSiteContext,
}

impl AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { base: AllocationSiteContext::new(isolate) } }

    #[inline]
    pub unsafe fn EnterNewScope(this: *mut Self) -> Handle_AllocationSite {
        let mut scope_site = Handle_AllocationSite::new();
        if AllocationSiteContext::top(this as *mut AllocationSiteContext).is_null() {
            // We are creating the top level AllocationSite as opposed to a nested
            // AllocationSite.
            AllocationSiteContext::InitializeTraversal(
                this as *mut AllocationSiteContext,
                Factory::NewAllocationSite(Isolate::factory(AllocationSiteContext::isolate(
                    this as *mut AllocationSiteContext,
                ))),
            );
            scope_site = Handle_AllocationSite::new_Tagged_AllocationSite(
                AllocationSiteContext::top(this as *mut AllocationSiteContext).op_deref(),
                AllocationSiteContext::isolate(this as *mut AllocationSiteContext),
            );
            if FlagValues::trace_creation_allocation_sites.to_bool() {
                PrintF(
                    c"*** Creating top level AllocationSite %p\n".as_ptr(),
                    rt::va!(HeapObject::ptr(scope_site.op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void),
                );
            }
        } else {
            scope_site = Factory::NewAllocationSite(Isolate::factory(AllocationSiteContext::isolate(
                this as *mut AllocationSiteContext,
            )));
            if FlagValues::trace_creation_allocation_sites.to_bool() {
                PrintF(
                    c"*** Creating nested AllocationSite (top, current, new) (%p, %p, %p)\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(
                            AllocationSiteContext::top(this as *mut AllocationSiteContext)
                                .op_arrow()
                                .op_arrow()
                                .op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(
                            AllocationSiteContext::current(this as *mut AllocationSiteContext)
                                .op_arrow()
                                .op_arrow()
                                .op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(scope_site.op_arrow().op_arrow() as *const HeapObject) as *mut rt::c_void
                    ),
                );
            }
            AllocationSite::set_nested_site(
                AllocationSiteContext::current(this as *mut AllocationSiteContext).op_arrow().op_arrow().op_arrow(),
                Tagged_Union_Smi_AllocationSite::new_AllocationSite(scope_site.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            AllocationSiteContext::update_current_site(this as *mut AllocationSiteContext, scope_site.op_deref());
        }
        scope_site
    }

    #[inline]
    pub unsafe fn ExitScope(this: *mut Self, scope_site: DirectHandle_AllocationSite, object: DirectHandle_JSObject) {
        if object.is_null() {
            return;
        }
        AllocationSite::set_boilerplate(
            scope_site.op_arrow().op_arrow().op_arrow(),
            object.op_deref(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        if FlagValues::trace_creation_allocation_sites.to_bool() {
            let top_level: bool = !scope_site.is_null()
                && AllocationSiteContext::top(this as *mut AllocationSiteContext)
                    .is_identical_to_AllocationSite(scope_site);
            if top_level {
                PrintF(
                    c"*** Setting AllocationSite %p transition_info %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(scope_site.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                            as *mut rt::c_void,
                        HeapObject::ptr(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base)
                            as *mut rt::c_void
                    ),
                );
            } else {
                PrintF(
                    c"*** Setting AllocationSite (%p, %p) transition_info %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(
                            AllocationSiteContext::top(this as *mut AllocationSiteContext)
                                .op_arrow()
                                .op_arrow()
                                .op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(scope_site.op_arrow().op_arrow().op_arrow() as *const HeapObject)
                            as *mut rt::c_void,
                        HeapObject::ptr(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base)
                            as *mut rt::c_void
                    ),
                );
            }
        }
    }

    pub const kCopying: bool = false;
}

pub unsafe fn DeepWalk(
    object: Handle_JSObject,
    site_context: *mut AllocationSiteCreationContext,
) -> MaybeDirectHandle_JSObject {
    let mut v = JSObjectWalkVisitor_AllocationSiteCreationContext::new(site_context);
    let result = MaybeDirectHandle_JSObject::new_JSObject_MaybeHandle_JSObject(
        JSObjectWalkVisitor_AllocationSiteCreationContext::StructureWalk(&raw mut v, object),
    );
    result
}

pub unsafe fn DeepCopy(
    object: Handle_JSObject,
    site_context: *mut AllocationSiteUsageContext,
) -> MaybeDirectHandle_JSObject {
    let mut v = JSObjectWalkVisitor_AllocationSiteUsageContext::new(site_context);
    let copy = MaybeDirectHandle_JSObject::new_JSObject_MaybeHandle_JSObject(
        JSObjectWalkVisitor_AllocationSiteUsageContext::StructureWalk(&raw mut v, object),
    );
    copy
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteralHelper {
    pub _empty: u8,
}

impl ObjectLiteralHelper {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        description: Handle_HeapObject,
        flags: i32,
        allocation: AllocationType,
    ) -> Handle_JSObject {
        let object_boilerplate_description = Cast_e84f(description, SourceLocation::CurrentIfDebug());
        CreateObjectLiteral(
            isolate,
            DirectHandle_ObjectBoilerplateDescription::new_ObjectBoilerplateDescription(object_boilerplate_description),
            flags,
            allocation,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteralHelper {
    pub _empty: u8,
}

impl ArrayLiteralHelper {
    #[inline]
    pub unsafe fn Create(
        isolate: *mut Isolate,
        description: Handle_HeapObject,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle_JSObject {
        let array_boilerplate_description = Cast_32c9(description, SourceLocation::CurrentIfDebug());
        CreateArrayLiteral(
            isolate,
            DirectHandle_ArrayBoilerplateDescription::new_ArrayBoilerplateDescription(array_boilerplate_description),
            allocation,
        )
    }
}

pub unsafe fn CreateObjectLiteralWithNullProto(
    isolate: *mut Isolate,
    object_boilerplate_description: DirectHandle_ObjectBoilerplateDescription,
    flags: i32,
    allocation: AllocationType,
) -> Handle_JSObject {
    let native_context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    let use_fast_elements: bool = (flags & ObjectLiteral::kFastElements as i32) != 0;
    let number_of_properties = ObjectBoilerplateDescription::backing_store_size(
        object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
    );
    // Ignoring number_of_properties for force dictionary map with
    // __proto__:null.
    let map = direct_handle_Map(
        Context::slow_object_with_null_prototype_map(native_context.op_arrow().op_arrow().op_arrow() as *const Context),
        isolate,
    );
    let boilerplate = Factory::NewFastOrSlowJSObjectFromMap_i32(
        Isolate::factory(isolate),
        map,
        number_of_properties,
        allocation,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    // Normalize the elements of the boilerplate to save space if needed.
    if !use_fast_elements {
        JSObject::NormalizeElements(isolate, DirectHandle_JSObject::new_JSObject(boilerplate));
    }
    // TODO(leszeks): This path could be faster, e.g. we could populate the
    // property dictionary directly.
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
    );
    for index in 0..length {
        let key = DirectHandle_30d8::new_Tagged_a697(
            ObjectBoilerplateDescription::name(object_boilerplate_description.op_arrow().op_arrow().op_arrow(), index),
            isolate,
        );
        let mut value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::value(object_boilerplate_description.op_arrow().op_arrow().op_arrow(), index),
            isolate,
        );
        let mut ho_value = DirectHandle_HeapObject::new();
        if TryCast_HeapObject_Object_DirectHandle(value, &raw mut ho_value) {
            let mut array_desc = DirectHandle_ArrayBoilerplateDescription::new();
            if TryCast_55aa(ho_value, &raw mut array_desc) {
                value = DirectHandle_Object::new_JSObject(CreateArrayLiteral(isolate, array_desc, allocation));
            } else {
                let mut obj_desc = DirectHandle_ObjectBoilerplateDescription::new();
                if TryCast_148a(ho_value, &raw mut obj_desc) {
                    value = DirectHandle_Object::new_JSObject(CreateObjectLiteral(
                        isolate,
                        obj_desc,
                        ObjectBoilerplateDescription::flags(obj_desc.op_arrow().op_arrow().op_arrow()),
                        allocation,
                    ));
                }
            }
        }
        let mut element_index: u32 = 0;
        if Object::ToArrayIndex(key.op_deref().base, &raw mut element_index) {
            // Array index (uint32).
            JSObject::SetOwnElementIgnoreAttributes(
                DirectHandle_JSObject::new_JSObject(boilerplate),
                element_index as usize,
                value,
                NONE,
            )
            .Check();
        } else {
            let name = DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(Cast_9938(
                key,
                SourceLocation::CurrentIfDebug(),
            ));
            JSObject::SetOwnPropertyIgnoreAttributes(
                DirectHandle_JSObject::new_JSObject(boilerplate),
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                value,
                NONE,
            )
            .Check();
        }
    }
    boilerplate
}

// Helper class for iterating an ObjectBoilerplateDescription for use with
// JSDataObjectBuilder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionIterator {
    pub object_boilerplate_description_: DirectHandle_ObjectBoilerplateDescription,
    pub isolate_: *mut Isolate,
    pub allocation_: AllocationType,
    pub i_: i32,
    pub start_: i32,
    pub length_: i32,
    pub materialized_values_: SmallVector_Handle_Object_4,
}

impl rt::Destroy for ObjectBoilerplateDescriptionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectBoilerplateDescriptionIterator) {
        ObjectBoilerplateDescriptionIterator::dtor(this)
    }
}

impl ObjectBoilerplateDescriptionIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_Handle_Object_4::dtor(&raw mut (*this).materialized_values_); }

    pub const kMayHaveDuplicateKeys: bool = false;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        object_boilerplate_description: DirectHandle_ObjectBoilerplateDescription,
        isolate: *mut Isolate,
        allocation: AllocationType,
    ) {
        (*this).object_boilerplate_description_ = object_boilerplate_description;
        (*this).isolate_ = isolate;
        (*this).allocation_ = allocation;
        (*this).i_ = 0;
        (*this).start_ = 0;
        (*this).length_ = ObjectBoilerplateDescription::boilerplate_properties_count(
            (*this).object_boilerplate_description_.op_arrow().op_arrow().op_arrow(),
        );
        (*this).materialized_values_ = rt::zeroed!(SmallVector_Handle_Object_4);
        SmallVector_Handle_Object_4::ctor(&raw mut (*this).materialized_values_);
        while (*this).i_ < (*this).length_ {
            if IsInternalizedString(
                ObjectBoilerplateDescription::name(
                    object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
                    (*this).i_,
                )
                .base,
            ) {
                break;
            }
            (*this).i_ = (*this).i_.wrapping_add(1);
        }
        (*this).start_ = (*this).i_;
    }

    #[inline]
    pub unsafe fn GetKey(this: *mut Self) -> Handle_InternalizedString {
        handle_InternalizedString(
            Cast_8210(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description_.op_arrow().op_arrow().op_arrow(),
                    (*this).i_,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        )
    }

    #[inline]
    pub unsafe fn GetValue(this: *mut Self, will_revisit: bool) -> Handle_Object {
        let mut value = Handle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::value(
                (*this).object_boilerplate_description_.op_arrow().op_arrow().op_arrow(),
                (*this).i_,
            ),
            (*this).isolate_,
        );
        let mut ho_value = Handle_HeapObject::new();
        if TryCast_HeapObject_Object_Handle(value, &raw mut ho_value) {
            let mut array_desc = Handle_ArrayBoilerplateDescription::new();
            if TryCast_0db3(ho_value, &raw mut array_desc) {
                value = Handle_Object::new_JSObject(CreateArrayLiteral(
                    (*this).isolate_,
                    DirectHandle_ArrayBoilerplateDescription::new_ArrayBoilerplateDescription(array_desc),
                    (*this).allocation_,
                ));
                if will_revisit {
                    SmallVector_Handle_Object_4::push_back(&raw mut (*this).materialized_values_, value);
                }
            } else {
                let mut obj_desc = Handle_ObjectBoilerplateDescription::new();
                if TryCast_d742(ho_value, &raw mut obj_desc) {
                    value = Handle_Object::new_JSObject(CreateObjectLiteral(
                        (*this).isolate_,
                        DirectHandle_ObjectBoilerplateDescription::new_ObjectBoilerplateDescription(obj_desc),
                        ObjectBoilerplateDescription::flags(obj_desc.op_arrow().op_arrow()),
                        (*this).allocation_,
                    ));
                    if will_revisit {
                        SmallVector_Handle_Object_4::push_back(&raw mut (*this).materialized_values_, value);
                    }
                }
            }
        }
        value
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        if (*this).i_ >= (*this).length_ {
            return;
        }
        (*this).i_ = (*this).i_.wrapping_add(1);
        while (*this).i_ < (*this).length_ {
            if IsInternalizedString(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description_.op_arrow().op_arrow().op_arrow(),
                    (*this).i_,
                )
                .base,
            ) {
                break;
            }
            (*this).i_ = (*this).i_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Done(this: *mut Self) -> bool { (*this).i_ >= (*this).length_ }
}

// Helper class for revisiting values already iterated by this iterator, in
// particular avoiding re-materialising nested values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionIterator_RevisitValueIterator {
    pub object_boilerplate_description: DirectHandle_ObjectBoilerplateDescription,
    pub materialized_values_it: *mut Handle_Object,
    pub materialized_values_end: *mut Handle_Object,
    pub isolate: *mut Isolate,
    pub i: i32,
    pub length: i32,
}

impl ObjectBoilerplateDescriptionIterator_RevisitValueIterator {
    #[inline]
    pub unsafe fn GetNext(this: *mut Self) -> Tagged_Object {
        let mut value = ObjectBoilerplateDescription::value(
            (*this).object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
            (*this).i,
        );
        // Potentially re-use an already materialized value.
        if IsArrayBoilerplateDescription(value) || IsObjectBoilerplateDescription(value) {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpLTImpl_09e0((*this).materialized_values_it, (*this).materialized_values_end);
            rt::check!(_cmp, V8_Fatal, c"materialized_values_it < materialized_values_end");
            let v_1 = (*this).materialized_values_it;
            (*this).materialized_values_it = v_1.add(1);
            value = (*v_1).op_deref();
        }
        // Advance to the next string name.
        (*this).i = (*this).i.wrapping_add(1);
        while (*this).i < (*this).length {
            if IsInternalizedString(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
                    (*this).i,
                )
                .base,
            ) {
                break;
            }
            (*this).i = (*this).i.wrapping_add(1);
        }
        value
    }
}

impl ObjectBoilerplateDescriptionIterator {
    #[inline]
    pub unsafe fn RevisitValues(this: *mut Self) -> ObjectBoilerplateDescriptionIterator_RevisitValueIterator {
        let mut v_1 = rt::room!(ObjectBoilerplateDescriptionIterator_RevisitValueIterator);
        v_1.object_boilerplate_description = (*this).object_boilerplate_description_;
        v_1.materialized_values_it = SmallVector_Handle_Object_4::begin(&raw mut (*this).materialized_values_);
        v_1.materialized_values_end = SmallVector_Handle_Object_4::end(&raw mut (*this).materialized_values_);
        v_1.isolate = (*this).isolate_;
        v_1.i = (*this).start_;
        v_1.length = ObjectBoilerplateDescription::boilerplate_properties_count(
            v_1.object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
        );
        v_1
    }
}

pub unsafe fn CreateObjectLiteral(
    isolate: *mut Isolate,
    object_boilerplate_description: DirectHandle_ObjectBoilerplateDescription,
    flags: i32,
    allocation: AllocationType,
) -> Handle_JSObject {
    let native_context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    let has_null_prototype: bool = (flags & ObjectLiteral::kHasNullPrototype as i32) != 0;
    if has_null_prototype {
        return CreateObjectLiteralWithNullProto(isolate, object_boilerplate_description, flags, allocation);
    }
    let use_fast_elements: bool = (flags & ObjectLiteral::kFastElements as i32) != 0;
    let number_of_properties = ObjectBoilerplateDescription::backing_store_size(
        object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
    );
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.op_arrow().op_arrow().op_arrow(),
    );
    // First iterate to count the elements and find the max element index.
    // TODO(leszeks): We could already at parse-time figure out if there are any
    // elements and avoid this step.
    let mut element_count: i32 = 0;
    let mut max_element_index: u32 = 0;
    for i in 0..length {
        let mut element_index: u32 = 0;
        if Object::ToArrayIndex(
            ObjectBoilerplateDescription::name(object_boilerplate_description.op_arrow().op_arrow().op_arrow(), i).base,
            &raw mut element_index,
        ) {
            element_count = element_count.wrapping_add(1);
            if element_index > max_element_index {
                max_element_index = element_index;
            }
        }
    }
    // Then allocate the appropriate element container.
    let mut elements = DirectHandle_FixedArray::new();
    let mut elements_kind: ElementsKind = 0;
    if use_fast_elements {
        elements_kind = HOLEY_ELEMENTS;
        if element_count > 0 {
            elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                max_element_index.wrapping_add(1),
                allocation_type::kYoung,
            ));
        } else {
            elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
    } else {
        elements_kind = DICTIONARY_ELEMENTS;
        elements = DirectHandle_FixedArray::new_NumberDictionary(HashTable_NumberDictionary_b611::New_Isolate(
            isolate,
            element_count as u32,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
    }
    // Fill the element container with values.
    for i in 0..length {
        let mut element_index: u32 = 0;
        if !Object::ToArrayIndex(
            ObjectBoilerplateDescription::name(object_boilerplate_description.op_arrow().op_arrow().op_arrow(), i).base,
            &raw mut element_index,
        ) {
            continue;
        }
        let mut value = direct_handle_Object(
            ObjectBoilerplateDescription::value(object_boilerplate_description.op_arrow().op_arrow().op_arrow(), i),
            isolate,
        );
        let mut ho_value = DirectHandle_HeapObject::new();
        if TryCast_HeapObject_Object_DirectHandle(value, &raw mut ho_value) {
            let mut array_desc = DirectHandle_ArrayBoilerplateDescription::new();
            if TryCast_55aa(ho_value, &raw mut array_desc) {
                value = DirectHandle_Object::new_JSObject(CreateArrayLiteral(isolate, array_desc, allocation));
            } else {
                let mut obj_desc = DirectHandle_ObjectBoilerplateDescription::new();
                if TryCast_148a(ho_value, &raw mut obj_desc) {
                    value = DirectHandle_Object::new_JSObject(CreateObjectLiteral(
                        isolate,
                        obj_desc,
                        ObjectBoilerplateDescription::flags(obj_desc.op_arrow().op_arrow().op_arrow()),
                        allocation,
                    ));
                }
            }
        }
        if use_fast_elements {
            TaggedArrayBase_FixedArray_Object::set(
                elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                element_index,
                value.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        } else {
            let dict = Cast_NumberDictionary_015a(elements, SourceLocation::CurrentIfDebug());
            let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                NONE,
                property_constness::kConst,
                0,
            );
            Dictionary_NumberDictionary_34b2::UncheckedAdd_Isolate_DirectHandle(
                isolate,
                dict,
                element_index,
                value,
                details,
            );
        }
    }
    if !use_fast_elements {
        let dict = Cast_NumberDictionary_015a(elements, SourceLocation::CurrentIfDebug());
        HashTableBase::SetInitialNumberOfElements(
            &raw mut (*dict.op_arrow().op_arrow().op_arrow()).base.base.base,
            element_count,
        );
        NumberDictionary::UpdateMaxNumberKey(
            dict.op_arrow().op_arrow().op_arrow(),
            max_element_index,
            DirectHandle_JSObject::new_JSObject(Handle_JSObject::null()),
        );
    }
    // Finally, use JSDataObjectBuilder to build the object itself.
    rt::local!(builder, JSDataObjectBuilder);
    JSDataObjectBuilder::ctor(
        builder,
        isolate,
        elements_kind,
        number_of_properties,
        DirectHandle_Map::new(),
        JSDataObjectBuilder::kNormalHeapNumbers,
    );
    {
        rt::temp!(t_1, ObjectBoilerplateDescriptionIterator);
        ObjectBoilerplateDescriptionIterator::ctor(t_1.p(), object_boilerplate_description, isolate, allocation);
        JSDataObjectBuilder::BuildFromIterator_8e13(
            builder,
            t_1.live(),
            MaybeDirectHandle_FixedArrayBase::new_FixedArray(elements),
        )
    }
}

pub unsafe fn CreateArrayLiteral(
    isolate: *mut Isolate,
    array_boilerplate_description: DirectHandle_ArrayBoilerplateDescription,
    allocation: AllocationType,
) -> Handle_JSObject {
    let constant_elements_kind =
        ArrayBoilerplateDescription::elements_kind(array_boilerplate_description.op_arrow().op_arrow().op_arrow());
    let constant_elements_values = Handle_FixedArrayBase::new_Tagged_FixedArrayBase(
        ArrayBoilerplateDescription::constant_elements(array_boilerplate_description.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    // Create the JSArray.
    let mut copied_elements_values = Handle_FixedArrayBase::new();
    if IsDoubleElementsKind(constant_elements_kind) {
        copied_elements_values = Handle_FixedArrayBase::new_FixedDoubleArray(Factory::CopyFixedDoubleArray(
            Isolate::factory(isolate),
            Cast_FixedDoubleArray_19de(constant_elements_values, SourceLocation::CurrentIfDebug()),
        ));
    } else {
        let is_cow: bool = HeapObject::map(constant_elements_values.op_arrow().op_arrow() as *const HeapObject)
            .base
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base);
        if is_cow {
            copied_elements_values = constant_elements_values;
        } else {
            let fixed_array_values =
                Cast_FixedArray_FixedArrayBase_Handle(constant_elements_values, SourceLocation::CurrentIfDebug());
            let fixed_array_values_copy = Factory::CopyFixedArray(Isolate::factory(isolate), fixed_array_values);
            copied_elements_values = Handle_FixedArrayBase::new_FixedArray(fixed_array_values_copy);
            let fixed_array_values_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*fixed_array_values.op_arrow().op_arrow()).base.base,
            ));
            for i in 0..fixed_array_values_len {
                let value = TaggedArrayBase_FixedArray_Object::get(
                    fixed_array_values_copy.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                let mut value_heap_object = Tagged_HeapObject::new();
                if !value
                    .base
                    .GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_const(isolate, &raw mut value_heap_object)
                {
                    continue;
                }
                if IsAnyHole_Tagged_HeapObject(value_heap_object) {
                    continue;
                }
                if IsArrayBoilerplateDescription_Tagged_HeapObject(value_heap_object) {
                    let _sub_scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate =
                        DirectHandle_ArrayBoilerplateDescription::new_Tagged_ArrayBoilerplateDescription_Isolate_ptr(
                            Cast_068c(value_heap_object, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                    let result =
                        DirectHandle_JSObject::new_JSObject(CreateArrayLiteral(isolate, boilerplate, allocation));
                    TaggedArrayBase_FixedArray_Object::set(
                        fixed_array_values_copy.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                } else if IsObjectBoilerplateDescription_Tagged_HeapObject(value_heap_object) {
                    let _sub_scope_2 = rt::scoped(HandleScope::new(isolate));
                    let boilerplate =
                        DirectHandle_ObjectBoilerplateDescription::new_Tagged_ObjectBoilerplateDescription(
                            Cast_4329(value_heap_object, SourceLocation::CurrentIfDebug()),
                            isolate,
                        );
                    let result = DirectHandle_JSObject::new_JSObject(CreateObjectLiteral(
                        isolate,
                        boilerplate,
                        ObjectBoilerplateDescription::flags(boilerplate.op_arrow().op_arrow().op_arrow()),
                        allocation,
                    ));
                    TaggedArrayBase_FixedArray_Object::set(
                        fixed_array_values_copy.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
            }
        }
    }
    Handle_JSObject::new_JSArray(Factory::NewJSArrayWithElements_u32(
        Isolate::factory(isolate),
        DirectHandle_FixedArrayBase::new_FixedArrayBase(copied_elements_values),
        constant_elements_kind,
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            copied_elements_values.op_arrow().op_arrow(),
        )),
        allocation,
    ))
}

pub unsafe fn CreateLiteralWithoutAllocationSite_ArrayLiteralHelper(
    isolate: *mut Isolate,
    description: Handle_HeapObject,
    flags: i32,
) -> MaybeDirectHandle_JSObject {
    MaybeDirectHandle_JSObject::new_JSObject(ArrayLiteralHelper::Create(
        isolate,
        description,
        flags,
        allocation_type::kYoung,
    ))
}

pub unsafe fn CreateLiteralWithoutAllocationSite_ObjectLiteralHelper(
    isolate: *mut Isolate,
    description: Handle_HeapObject,
    flags: i32,
) -> MaybeDirectHandle_JSObject {
    MaybeDirectHandle_JSObject::new_JSObject(ObjectLiteralHelper::Create(
        isolate,
        description,
        flags,
        allocation_type::kYoung,
    ))
}

pub unsafe fn CreateLiteral_ArrayLiteralHelper(
    isolate: *mut Isolate,
    maybe_vector: Handle_HeapObject,
    literals_index: i32,
    description: Handle_HeapObject,
    flags: i32,
) -> MaybeDirectHandle_JSObject {
    if !IsFeedbackVector_Tagged_HeapObject(maybe_vector.op_deref()) {
        return CreateLiteralWithoutAllocationSite_ArrayLiteralHelper(isolate, description, flags);
    }
    let vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    let literals_slot = FeedbackVector::ToSlot(literals_index as isize);
    let _cmp = CmpLTImpl_i32_u32(
        literals_slot.ToInt(),
        *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(vector.op_arrow().op_arrow())),
    );
    rt::check!(_cmp, V8_Fatal, c"literals_slot.ToInt() < vector->length().value()");
    let literal_site = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Cast_Object_MaybeObject_Tagged(
            FeedbackVector::Get(vector.op_arrow().op_arrow(), literals_slot),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut site = Handle_AllocationSite::new();
    let mut boilerplate = Handle_JSObject::new();
    if HasBoilerplate(DirectHandle_Object::new_Object(literal_site)) {
        site = Cast_AllocationSite_Object_Handle(literal_site, SourceLocation::CurrentIfDebug());
        boilerplate = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            AllocationSite::boilerplate(site.op_arrow().op_arrow()),
            isolate,
        );
    } else {
        // Eagerly create AllocationSites for literals that contain an Array.
        let needs_initial_allocation_site: bool = (flags & AggregateLiteral::kNeedsInitialAllocationSite as i32) != 0;
        if !needs_initial_allocation_site && IsUninitializedLiteralSite(literal_site.op_deref()) {
            PreInitializeLiteralSite(DirectHandle_FeedbackVector::new_FeedbackVector(vector), literals_slot);
            return CreateLiteralWithoutAllocationSite_ArrayLiteralHelper(isolate, description, flags);
        } else {
            boilerplate = ArrayLiteralHelper::Create(isolate, description, flags, allocation_type::kOld);
        }
        // Install AllocationSite objects.
        let mut creation_context = AllocationSiteCreationContext::new(isolate);
        site = AllocationSiteCreationContext::EnterNewScope(&raw mut creation_context);
        if DeepWalk(boilerplate, &raw mut creation_context).IsEmpty() {
            return MaybeDirectHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        AllocationSiteCreationContext::ExitScope(
            &raw mut creation_context,
            DirectHandle_AllocationSite::new_AllocationSite(site),
            DirectHandle_JSObject::new_JSObject(boilerplate),
        );
        FeedbackVector::SynchronizedSet(
            vector.op_arrow().op_arrow(),
            literals_slot,
            Tagged_MaybeObject::new_AllocationSite(site.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
    let track_allocation_site: bool = (flags & AggregateLiteral::kDisableAllocationSiteTracking as i32) == 0;
    // Copy the existing boilerplate.
    let mut usage_context = AllocationSiteUsageContext::new(isolate, site, track_allocation_site);
    AllocationSiteUsageContext::EnterNewScope(&raw mut usage_context);
    let copy = DeepCopy(boilerplate, &raw mut usage_context);
    copy
}

pub unsafe fn CreateLiteral_ObjectLiteralHelper(
    isolate: *mut Isolate,
    maybe_vector: Handle_HeapObject,
    literals_index: i32,
    description: Handle_HeapObject,
    flags: i32,
) -> MaybeDirectHandle_JSObject {
    if !IsFeedbackVector_Tagged_HeapObject(maybe_vector.op_deref()) {
        return CreateLiteralWithoutAllocationSite_ObjectLiteralHelper(isolate, description, flags);
    }
    let vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    let literals_slot = FeedbackVector::ToSlot(literals_index as isize);
    let _cmp = CmpLTImpl_i32_u32(
        literals_slot.ToInt(),
        *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(vector.op_arrow().op_arrow())),
    );
    rt::check!(_cmp, V8_Fatal, c"literals_slot.ToInt() < vector->length().value()");
    let literal_site = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Cast_Object_MaybeObject_Tagged(
            FeedbackVector::Get(vector.op_arrow().op_arrow(), literals_slot),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut site = Handle_AllocationSite::new();
    let mut boilerplate = Handle_JSObject::new();
    if HasBoilerplate(DirectHandle_Object::new_Object(literal_site)) {
        site = Cast_AllocationSite_Object_Handle(literal_site, SourceLocation::CurrentIfDebug());
        boilerplate = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(
            AllocationSite::boilerplate(site.op_arrow().op_arrow()),
            isolate,
        );
    } else {
        // Eagerly create AllocationSites for literals that contain an Array.
        let needs_initial_allocation_site: bool = (flags & AggregateLiteral::kNeedsInitialAllocationSite as i32) != 0;
        if !needs_initial_allocation_site && IsUninitializedLiteralSite(literal_site.op_deref()) {
            PreInitializeLiteralSite(DirectHandle_FeedbackVector::new_FeedbackVector(vector), literals_slot);
            return CreateLiteralWithoutAllocationSite_ObjectLiteralHelper(isolate, description, flags);
        } else {
            boilerplate = ObjectLiteralHelper::Create(isolate, description, flags, allocation_type::kOld);
        }
        // Install AllocationSite objects.
        let mut creation_context = AllocationSiteCreationContext::new(isolate);
        site = AllocationSiteCreationContext::EnterNewScope(&raw mut creation_context);
        if DeepWalk(boilerplate, &raw mut creation_context).IsEmpty() {
            return MaybeDirectHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        AllocationSiteCreationContext::ExitScope(
            &raw mut creation_context,
            DirectHandle_AllocationSite::new_AllocationSite(site),
            DirectHandle_JSObject::new_JSObject(boilerplate),
        );
        FeedbackVector::SynchronizedSet(
            vector.op_arrow().op_arrow(),
            literals_slot,
            Tagged_MaybeObject::new_AllocationSite(site.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
    let track_allocation_site: bool = (flags & AggregateLiteral::kDisableAllocationSiteTracking as i32) == 0;
    // Copy the existing boilerplate.
    let mut usage_context = AllocationSiteUsageContext::new(isolate, site, track_allocation_site);
    AllocationSiteUsageContext::EnterNewScope(&raw mut usage_context);
    let copy = DeepCopy(boilerplate, &raw mut usage_context);
    copy
}

pub unsafe fn InstantiateIfSharedFunctionInfo(
    context: DirectHandle_Context,
    isolate: *mut Isolate,
    js_proto: DirectHandle_JSObject,
    mut value: DirectHandle_Object,
    feedback_cell_array: DirectHandle_ClosureFeedbackCellArray,
    object_boilerplate_description: Handle_ObjectBoilerplateDescription,
    start_slot: i32,
    current_slot: *mut i32,
) -> DirectHandle_Object {
    let mut shared = DirectHandle_SharedFunctionInfo::new();
    if !TryCast_4502(value, &raw mut shared) {
        return value;
    }
    if !(*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() || !IsInRange_i32_i32(*current_slot, 0, kMaxUInt16) {
        let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
            TaggedArrayBase_ebc1::get(
                feedback_cell_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ebc1,
                *current_slot as u32,
            ),
            isolate,
        );
        {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, isolate, shared, context);
            value = DirectHandle_Object::new_JSFunction(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(
                    Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                    allocation_type::kYoung,
                ),
            ));
        }
        *current_slot = (*current_slot).wrapping_add(1);
        return value;
    }
    let proto_map =
        direct_handle_Map(HeapObject::map(&raw const (*js_proto.op_arrow().op_arrow().op_arrow()).base.base), isolate);
    let mut closure_info = Tagged_PrototypeSharedClosureInfo::new();
    if Map::TryGetPrototypeSharedClosureInfo(proto_map.op_arrow().op_arrow().op_arrow(), &raw mut closure_info) {
        // We already have closure infos on this prototype, this means we
        // already called SetPrototypeProperties on it and some closures were
        // set up. We can only take the lazy closure path if the context
        // is the same.
        if PrototypeSharedClosureInfo::context(closure_info.op_arrow())
            .base
            .base
            .op_eq_1_usize(context.op_deref().base.base)
            && object_boilerplate_description
                .op_deref()
                .base
                .base
                .op_eq_1_usize(PrototypeSharedClosureInfo::boilerplate_description(closure_info.op_arrow()).base.base)
        {
            // fast path
            SharedFunctionInfo::set_feedback_slot(shared.op_arrow().op_arrow().op_arrow(), *current_slot as u16);
        } else {
            // not lazy allocation
            let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
                TaggedArrayBase_ebc1::get(
                    feedback_cell_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ebc1,
                    *current_slot as u32,
                ),
                isolate,
            );
            {
                rt::local!(t_2, Factory_JSFunctionBuilder);
                Factory_JSFunctionBuilder::ctor(t_2, isolate, shared, context);
                value = DirectHandle_Object::new_JSFunction(Factory_JSFunctionBuilder::Build(
                    Factory_JSFunctionBuilder::set_allocation_type(
                        Factory_JSFunctionBuilder::set_feedback_cell(t_2, feedback_cell),
                        allocation_type::kYoung,
                    ),
                ));
            }
        }
    } else {
        // We do not have closure_info
        let val: Tagged_PrototypeSharedClosureInfo = Factory::NewPrototypeSharedClosureInfo(
            Isolate::factory(isolate),
            DirectHandle_ObjectBoilerplateDescription::new_ObjectBoilerplateDescription(object_boilerplate_description),
            context,
            feedback_cell_array,
        )
        .op_deref();
        Map::SetPrototypeSharedClosureInfo(proto_map.op_arrow().op_arrow().op_arrow(), val);
        SharedFunctionInfo::set_feedback_slot(shared.op_arrow().op_arrow().op_arrow(), *current_slot as u16);
    }
    *current_slot = (*current_slot).wrapping_add(1);
    value
}

pub unsafe fn Runtime_CreateObjectLiteral(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateObjectLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateObjectLiteral(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 0);
    let literals_index = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let description = RuntimeArguments::at_ObjectBoilerplateDescription(&raw const args, 2);
    let flags = RuntimeArguments::smi_value_at(&raw const args, 3);
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !CreateLiteral_ObjectLiteralHelper(
        isolate,
        maybe_vector,
        literals_index,
        Handle_HeapObject::new_ObjectBoilerplateDescription(description),
        flags,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn SetPrototypePropertiesSlow(
    isolate: *mut Isolate,
    context: DirectHandle_Context,
    obj: DirectHandle_JSAny,
    object_boilerplate_description: Handle_ObjectBoilerplateDescription,
    feedback_cell_array: DirectHandle_ClosureFeedbackCellArray,
    current_slot: *mut i32,
    start_index: i32,
) -> MaybeDirectHandle_Object {
    let mut result = MaybeDirectHandle_Object::new();
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.op_arrow().op_arrow(),
    );
    for index in start_index..length {
        let mut proto = DirectHandle_Object::new();
        if !Runtime::GetObjectProperty(
            isolate,
            obj,
            DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            DirectHandle_JSAny::new(),
            std::ptr::null_mut::<bool>(),
        )
        .To_Object(&raw mut proto)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::name(object_boilerplate_description.op_arrow().op_arrow(), index).base,
            isolate,
        );
        let mut value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::value(object_boilerplate_description.op_arrow().op_arrow(), index),
            isolate,
        );
        let mut shared = DirectHandle_SharedFunctionInfo::new();
        if TryCast_4502(value, &raw mut shared) {
            let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
                TaggedArrayBase_ebc1::get(
                    feedback_cell_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ebc1,
                    {
                        let v_1 = *current_slot;
                        *current_slot = v_1.wrapping_add(1);
                        v_1
                    } as u32,
                ),
                isolate,
            );
            {
                rt::local!(t_2, Factory_JSFunctionBuilder);
                Factory_JSFunctionBuilder::ctor(t_2, isolate, shared, context);
                value = DirectHandle_Object::new_JSFunction(Factory_JSFunctionBuilder::Build(
                    Factory_JSFunctionBuilder::set_allocation_type(
                        Factory_JSFunctionBuilder::set_feedback_cell(t_2, feedback_cell),
                        allocation_type::kYoung,
                    ),
                ));
            }
        }
        if Runtime::SetObjectProperty(
            isolate,
            Cast_JSAny_Object_DirectHandle(proto, SourceLocation::CurrentIfDebug()),
            key,
            value,
            store_origin::kNamed,
            Nothing_ShouldThrow(),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        result = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
    }
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result.ToHandleChecked())
}

pub unsafe fn IsDefaultFunctionPrototype(js_proto: DirectHandle_JSObject, isolate: *mut Isolate) -> bool {
    // Object function prototype's map.
    let proto_map = HeapObject::map(&raw const (*js_proto.op_arrow().op_arrow().op_arrow()).base.base);
    // Check that the prototype is a plain JSObject with no elements.
    if Map::instance_type(proto_map.op_arrow()) != instance_types::JS_OBJECT_TYPE {
        return false;
    }
    if JSObject::elements(js_proto.op_arrow().op_arrow().op_arrow())
        .base
        .base
        .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
    {
        return false;
    }
    // Check that given function.prototype object has a default initial state:
    // it's extensible.
    if !Map::is_extensible(proto_map.op_arrow()) {
        return false;
    }
    // it's in dictionary mode.
    if !Map::is_dictionary_map(proto_map.op_arrow()) {
        return false;
    }
    // it has exactly one "constructor" property installed.
    if HashTableBase::NumberOfElements(
        &raw const (*JSReceiver::property_dictionary(js_proto.op_arrow().op_arrow().op_arrow() as *const JSReceiver)
            .op_arrow())
        .base
        .base
        .base
        .base,
    ) != 1
    {
        return false;
    }
    if HashTable_NameDictionary_bcd9::FindEntry_Isolate(
        &raw mut (*JSReceiver::property_dictionary(js_proto.op_arrow().op_arrow().op_arrow() as *const JSReceiver)
            .op_arrow())
        .base
        .base
        .base,
        isolate,
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::constructor_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .is_not_found()
    {
        return false;
    }
    // its prototype is the original and unmodified Object.prototype object.
    if HeapObject::map(Map::prototype(proto_map.op_arrow()).base.op_arrow())
        .base
        .base
        .op_ne_1_usize(Isolate::object_function_prototype_map(isolate).op_deref().base.base)
    {
        return false;
    }
    true
}

pub unsafe fn Runtime_SetPrototypeProperties(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetPrototypeProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPrototypeProperties(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let obj = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let object_boilerplate_description = RuntimeArguments::at_ObjectBoilerplateDescription(&raw const args, 1);
    let feedback_cell_array = DirectHandle_ClosureFeedbackCellArray::new_ClosureFeedbackCellArray(
        RuntimeArguments::at_ClosureFeedbackCellArray(&raw const args, 2),
    );
    let mut current_slot = RuntimeArguments::smi_value_at(&raw const args, 3);
    let start_slot = current_slot;
    // Proxy and any non-function not welcome
    if !IsJSFunction(obj.op_deref().base) {
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return result__.op_deref();
    }
    let acc_fun = Cast_JSFunction_JSAny_DirectHandle(obj, SourceLocation::CurrentIfDebug());
    if !JSFunction::has_prototype_slot(acc_fun.op_arrow().op_arrow().op_arrow())
        || !JSFunction::has_prototype_property(acc_fun.op_arrow().op_arrow().op_arrow())
    {
        let mut result___2 = DirectHandle_Object::new();
        let isolate___2 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .To_Object(&raw mut result___2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        return result___2.op_deref();
    }
    let prototype = JSFunction::GetFunctionPrototype(isolate, acc_fun);
    if IsNull(prototype.op_deref()) {
        let mut result___3 = DirectHandle_Object::new();
        let isolate___3 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .To_Object(&raw mut result___3)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        return result___3.op_deref();
    }
    let mut js_proto = DirectHandle_JSObject::new();
    if !TryCast_JSObject_Object_DirectHandle(prototype, &raw mut js_proto) {
        let mut result___4 = DirectHandle_Object::new();
        let isolate___4 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .To_Object(&raw mut result___4)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        return result___4.op_deref();
    }
    // Use the slow path for exotic receivers, interceptors, or access checks.
    let js_proto_map = HeapObject::map(&raw const (*js_proto.op_arrow().op_arrow().op_arrow()).base.base);
    if IsCustomElementsReceiverMap(js_proto_map)
        || IsJSTypedArrayMap(js_proto_map)
        || Map::is_access_check_needed(js_proto_map.op_arrow())
        || Map::has_named_interceptor(js_proto_map.op_arrow())
        || Map::has_indexed_interceptor(js_proto_map.op_arrow())
        || !JSObject::IsExtensible(isolate, js_proto)
    {
        let mut result___5 = DirectHandle_Object::new();
        let isolate___5 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .To_Object(&raw mut result___5)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
        return result___5.op_deref();
    }
    let is_default_func_prototype = IsDefaultFunctionPrototype(js_proto, isolate);
    // It should now be safe to perform a fast merge
    let mut result = MaybeDirectHandle_Object::new();
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.op_arrow().op_arrow(),
    );
    if is_default_func_prototype {
        for index in 0..length {
            let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::name(object_boilerplate_description.op_arrow().op_arrow(), index).base,
                isolate,
            );
            let mut value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::value(object_boilerplate_description.op_arrow().op_arrow(), index),
                isolate,
            );
            value = InstantiateIfSharedFunctionInfo(
                context,
                isolate,
                js_proto,
                value,
                feedback_cell_array,
                object_boilerplate_description,
                start_slot,
                &raw mut current_slot,
            );
            let name = Cast_String__Object_DirectHandle(key, SourceLocation::CurrentIfDebug());
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(js_proto),
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                LookupIterator::OWN,
            );
            if IsSharedFunctionInfo(value.op_deref()) {
                let accessor_info = DirectHandle_AccessorInfo::new_AccessorInfo(Factory::lazy_closure_accessor(
                    Isolate::factory(isolate),
                ));
                let isolate___6 = isolate;
                if JSObject::SetAccessor(
                    js_proto,
                    DirectHandle_Name::new_String__DirectHandle_String_(name),
                    accessor_info,
                    NONE,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
                    );
                }
            } else if Object::TransitionAndWriteDataProperty(
                it,
                value,
                NONE,
                Just_ShouldThrow_148(kDontThrow),
                store_origin::kNamed,
            )
            .IsEmpty()
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            result = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
        }
    } else {
        // Make sure None of the keys we are writing to are setters/getters
        // TODO(rherouart): if prototype is empty we can skip these checks
        for index in 0..length {
            let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::name(object_boilerplate_description.op_arrow().op_arrow(), index).base,
                isolate,
            );
            let mut value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::value(object_boilerplate_description.op_arrow().op_arrow(), index),
                isolate,
            );
            rt::check!(IsName(key.op_deref()), V8_Fatal, c"IsName(*key)");
            rt::local!(lookup_key, PropertyKey);
            PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key);
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(js_proto),
                *lookup_key,
                LookupIterator::PROTOTYPE_CHAIN,
            );
            let it_state = LookupIterator::state(it);
            if it_state != LookupIterator::NOT_FOUND
                && (it_state != LookupIterator::DATA || LookupIterator::IsReadOnly(it))
            {
                let mut result___6 = DirectHandle_Object::new();
                let isolate___7 = isolate;
                if !SetPrototypePropertiesSlow(
                    isolate,
                    context,
                    obj,
                    object_boilerplate_description,
                    feedback_cell_array,
                    &raw mut current_slot,
                    index,
                )
                .To_Object(&raw mut result___6)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
                    );
                }
                return result___6.op_deref();
            }
            if it_state == LookupIterator::DATA && LookupIterator::HolderIsReceiverOrHiddenPrototype(it) {
                let mut shared = DirectHandle_SharedFunctionInfo::new();
                if TryCast_4502(value, &raw mut shared) {
                    // If we were to set an existing property to a SharedFunctionInfo,
                    // there would be the risk of it being returned from IC without being
                    // instantiated.
                    let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
                        TaggedArrayBase_ebc1::get(
                            feedback_cell_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ebc1,
                            current_slot as u32,
                        ),
                        isolate,
                    );
                    {
                        rt::local!(t_1, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(t_1, isolate, shared, context);
                        value = DirectHandle_Object::new_JSFunction(Factory_JSFunctionBuilder::Build(
                            Factory_JSFunctionBuilder::set_allocation_type(
                                Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                                allocation_type::kYoung,
                            ),
                        ));
                    }
                    current_slot = current_slot.wrapping_add(1);
                }
                LookupIterator::UpdateProtector(it, MaybeDirectHandle_Object::new(), MaybeDirectHandle_Object::new());
                if Object::SetDataProperty(it, value).IsEmpty() {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
            } else {
                value = InstantiateIfSharedFunctionInfo(
                    context,
                    isolate,
                    js_proto,
                    value,
                    feedback_cell_array,
                    object_boilerplate_description,
                    start_slot,
                    &raw mut current_slot,
                );
                if IsSharedFunctionInfo(value.op_deref()) {
                    let accessor_info = DirectHandle_AccessorInfo::new_AccessorInfo(Factory::lazy_closure_accessor(
                        Isolate::factory(isolate),
                    ));
                    // Unlike SetDataProperty/TransitionAndWriteDataProperty, SetAccessor
                    // doesn't invalidate protectors, so do it here for e.g. `then` or
                    // `next` added to a watched prototype.
                    LookupIterator::UpdateProtector(
                        it,
                        MaybeDirectHandle_Object::new(),
                        MaybeDirectHandle_Object::new(),
                    );
                    let isolate___8 = isolate;
                    if JSObject::SetAccessor(
                        js_proto,
                        Cast_Name_Object_DirectHandle(key, SourceLocation::CurrentIfDebug()),
                        accessor_info,
                        NONE,
                    )
                    .IsEmpty()
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
                        );
                    }
                } else if Object::TransitionAndWriteDataProperty(
                    it,
                    value,
                    NONE,
                    Just_ShouldThrow_148(kDontThrow),
                    store_origin::kNamed,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
            }
            result = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
        }
    }
    result.ToHandleChecked().op_deref()
}

pub unsafe fn Runtime_CreateArrayLiteral(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateArrayLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateArrayLiteral(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 0);
    let literals_index = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let elements = RuntimeArguments::at_ArrayBoilerplateDescription(&raw const args, 2);
    let flags = RuntimeArguments::smi_value_at(&raw const args, 3);
    let mut result__ = DirectHandle_JSObject::new();
    let isolate__ = isolate;
    if !CreateLiteral_ArrayLiteralHelper(
        isolate,
        maybe_vector,
        literals_index,
        Handle_HeapObject::new_ArrayBoilerplateDescription(elements),
        flags,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_CreateRegExpLiteral(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateRegExpLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateRegExpLiteral(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 0);
    let index = RuntimeArguments::tagged_index_value_at(&raw const args, 1);
    let pattern = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 2));
    let flags = RuntimeArguments::smi_value_at(&raw const args, 3);
    if IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        let mut result__ = DirectHandle_JSRegExp::new();
        let isolate__ = isolate;
        if !JSRegExp::New(
            isolate,
            pattern,
            base_Flags_Flag_u32_bca5a::new_u32(flags as u32),
            JSRegExp::kNoBacktrackLimit,
        )
        .To_JSRegExp(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base);
    }
    let vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
    let literal_slot = FeedbackVector::ToSlot(index as isize);
    let literal_site = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Cast_Object_MaybeObject_Tagged(
            FeedbackVector::Get(vector.op_arrow().op_arrow(), literal_slot),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    rt::check!(!HasBoilerplate(literal_site), V8_Fatal, c"!HasBoilerplate(literal_site)");
    let mut regexp_instance = DirectHandle_JSRegExp::new();
    let isolate___2 = isolate;
    if !JSRegExp::New(isolate, pattern, base_Flags_Flag_u32_bca5a::new_u32(flags as u32), JSRegExp::kNoBacktrackLimit)
        .To_JSRegExp(&raw mut regexp_instance)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // JSRegExp literal sites are initialized in a two-step process:
    // Uninitialized-Preinitialized, and Preinitialized-Initialized.
    if IsUninitializedLiteralSite(literal_site.op_deref()) {
        PreInitializeLiteralSite(DirectHandle_FeedbackVector::new_FeedbackVector(vector), literal_slot);
        return Tagged_Object::new_TaggedImpl_1_usize(regexp_instance.op_deref().base.base);
    }
    let data = DirectHandle_RegExpData::new_Tagged_RegExpData(
        JSRegExp::data(regexp_instance.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        isolate,
    );
    let boilerplate = FactoryBase_Factory::NewRegExpBoilerplateDescription(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        data,
        Smi::FromInt(JSRegExp::flags(regexp_instance.op_arrow().op_arrow().op_arrow()).to_u32() as i32),
    );
    FeedbackVector::SynchronizedSet(
        vector.op_arrow().op_arrow(),
        literal_slot,
        Tagged_MaybeObject::new_RegExpBoilerplateDescription(boilerplate.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(regexp_instance.op_deref().base.base)
}
