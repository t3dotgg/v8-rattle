// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-literals.cc

use crate::instance_types;
use crate::include::v8_maybe::{kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast::{AggregateLiteral, ObjectLiteral};
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::{SmallVector_Handle_Object_4, base_kInlineSize_b0ac7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationType, ShouldThrow, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kMaxUInt16, kReleaseStore,
    new_js_object_type, store_origin,
};
use crate::src::copies::base::logging::{CmpLTImpl_09e0, CmpLTImpl_i32_u32};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_d16d, direct_handle_Object,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, kNullMaybeHandle};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::allocation_site_scopes::{AllocationSiteContext, AllocationSiteUsageContext};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    TryCast_0db3, TryCast_148a, TryCast_4502, TryCast_55aa, TryCast_HeapObject_Object_DirectHandle,
    TryCast_HeapObject_Object_Handle, TryCast_JSObject_Object_DirectHandle, TryCast_d742,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_82c5b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryShape,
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
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_ebc1, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    HeapObject, IsArrayBoilerplateDescription, IsArrayBoilerplateDescription_Tagged_HeapObject,
    IsFeedbackVector_Tagged_HeapObject, IsInternalizedString, IsJSArray_Tagged_HeapObject, IsJSFunction, IsJSObject,
    IsName, IsObjectBoilerplateDescription, IsObjectBoilerplateDescription_Tagged_HeapObject, IsSharedFunctionInfo,
    IsUninitializedHeapNumber,
};
use crate::src::objects::instance_type::IsJSTypedArrayMap;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_data_object_builder::JSDataObjectBuilder;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo, RegExpBoilerplateDescription,
};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{IsCustomElementsReceiverMap, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsAnyHole_Tagged_HeapObject, IsNull, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::{NONE, PropertyDetails, property_constness, property_kind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Union_Smi_AllocationSite, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_d88a};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{FeedbackSlot, PrintF};

pub unsafe fn IsUninitializedLiteralSite(literal_site: Tagged_Object) -> bool {
    literal_site.base.op_eq::<1>(Smi::zero().base)
}

pub unsafe fn HasBoilerplate(literal_site: DirectHandle<Object>) -> bool {
    !IsSmi_Tagged_Object(literal_site.internal_op_deref_const_1a7e3())
}

pub unsafe fn PreInitializeLiteralSite(vector: DirectHandle<FeedbackVector>, slot: FeedbackSlot) {
    FeedbackVector::SynchronizedSet(
        vector.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        slot,
        Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::FromInt(1)),
        UPDATE_WRITE_BARRIER,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWalkVisitor<ContextObject> {
    pub site_context_: *mut ContextObject,
}

impl<ContextObject: Copy> JSObjectWalkVisitor<ContextObject> {
    #[inline]
    pub unsafe fn new(site_context: *mut ContextObject) -> Self { Self { site_context_: site_context } }

    #[inline]
    pub unsafe fn site_context(this: *mut Self) -> *mut ContextObject { (*this).site_context_ }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate {
        AllocationSiteContext::isolate(Self::site_context(this) as *mut AllocationSiteContext)
    }
}

impl JSObjectWalkVisitor<AllocationSiteCreationContext> {
    #[inline]
    pub unsafe fn local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_a2f5e(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        value: Handle<JSObject>,
    ) -> MaybeHandle<JSObject> {
        // Dont create allocation sites for nested object literals
        if !IsJSArray_Tagged_HeapObject(value.internal_op_deref_const_a21ff().base) {
            return Self::local_StructureWalk_Handle_JSObject_fb19c(this, value);
        }
        let current_site = DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(
            AllocationSiteCreationContext::EnterNewScope(Self::site_context(this)),
        );
        let copy_of_value = Self::local_StructureWalk_Handle_JSObject_fb19c(this, value);
        AllocationSiteCreationContext::ExitScope(
            Self::site_context(this),
            current_site,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(value),
        );
        copy_of_value
    }

    pub unsafe fn local_StructureWalk_Handle_JSObject_fb19c(
        this: *mut Self,
        object: Handle<JSObject>,
    ) -> MaybeHandle<JSObject> {
        let isolate = Self::isolate(this);
        let copying = AllocationSiteCreationContext::kCopying;
        let check = StackLimitCheck::new(isolate);
        if check.HasOverflowed() {
            Isolate::StackOverflow(isolate);
            return MaybeHandle::<JSObject>::new();
        }
        if Map::is_deprecated(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ) {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::boilerplate_migration_access(isolate)));
            JSObject::MigrateInstance(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(object));
        }
        let copy = object;
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !IsJSArray_Tagged_HeapObject(copy.internal_op_deref_const_a21ff().base) {
            if JSReceiver::HasFastProperties(copy.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver) {
                let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                    Map::instance_descriptors(
                        HeapObject::map(copy.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                            .op_arrow(),
                    ),
                    isolate,
                );
                let mut range_1 = Map::IterateOwnDescriptors(
                    HeapObject::map(copy.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
                );
                let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                let end_1 = InternalIndex_Range::end(&raw mut range_1);
                while begin_1.op_ne(end_1) {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        i,
                    );
                    let index = FieldIndex::ForDetails(
                        HeapObject::map(copy.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                        details,
                    );
                    let raw = JSObject::RawFastPropertyAt(copy.internal_op_arrow_const_e867b().op_arrow(), index).base;
                    if IsJSObject(raw) {
                        let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                raw,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_a2f5e(
                            this,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                            value,
                        )
                        .internal_To_T_const_80_722a3(&raw mut value)
                        {
                            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            JSObject::FastPropertyAtPut(
                                copy.internal_op_arrow_const_e867b().op_arrow(),
                                index,
                                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                                UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().IsDouble() {
                        let mut value: Handle_d16d = if IsUninitializedHeapNumber(raw) {
                            Handle_d16d::new_T_172::<UninitializedHeapNumber>(
                                FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            )
                        } else {
                            let bits = HeapNumber::value_as_bits(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                                    raw,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                            );
                            Handle_d16d::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumberFromBits::<0>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                bits,
                            ))
                        };
                        JSObject::FastPropertyAtPut(
                            copy.internal_op_arrow_const_e867b().op_arrow(),
                            index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_693fd().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                    InternalIndex::op_inc(&raw mut begin_1);
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by DeepWalk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::MigrateInstance.
                let dict = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                    JSReceiver::property_dictionary(
                        copy.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    ),
                    isolate,
                );
                let key_indices =
                    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, dict);
                let key_indices_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        key_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                    ));
                for i in 0..key_indices_len {
                    let key_index =
                        InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            key_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        )) as usize);
                    let raw = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dict.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        key_index,
                    );
                    if !IsJSObject(raw) {
                        continue;
                    }
                    let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                            raw,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_a2f5e(
                        this,
                        DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                        value,
                    )
                    .internal_To_T_const_80_722a3(&raw mut value)
                    {
                        return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                    }
                    if copying {
                        Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                            { NameDictionary::kEntryValueIndex },
                            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                        >(
                            dict.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            key_index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                JSObject::elements(copy.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )) == 0
            {
                return MaybeHandle::<JSObject>::new_T_39::<JSObject>(copy);
            }
        }
        // Deep copy own elements.
        match JSObject::GetElementsKind(copy.internal_op_arrow_const_e867b().op_arrow()) {
            PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | HOLEY_ELEMENTS => {
                let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        JSObject::elements(copy.internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let elements_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                    ));
                if !HeapObject::map(elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .base
                    .base
                    .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
                {
                    for i in 0..elements_len {
                        let raw = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        );
                        if !IsJSObject(raw) {
                            continue;
                        }
                        let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                raw,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_a2f5e(
                            this,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                            value,
                        )
                        .internal_To_T_const_80_722a3(&raw mut value)
                        {
                            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut TaggedArrayBase_FixedArray_Object,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                                kDefaultMode,
                            );
                        }
                    }
                }
            }
            DICTIONARY_ELEMENTS => {
                let element_dictionary = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
                    JSObject::element_dictionary(copy.internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
                let mut range_2 = HashTableBase::IterateEntries(
                    element_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
                );
                let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
                let end_2 = InternalIndex_Range::end(&raw mut range_2);
                while begin_2.op_ne(end_2) {
                    'next: {
                        let i = InternalIndex::op_deref(&raw mut begin_2);
                        let raw = Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
                            { NumberDictionary::kEntryValueIndex },
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                            {
                                HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7
                            },
                        >(
                            element_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            i,
                        );
                        if !IsJSObject(raw) {
                            break 'next;
                        }
                        let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                raw,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_a2f5e(
                            this,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                            value,
                        )
                        .internal_To_T_const_80_722a3(&raw mut value)
                        {
                            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                                { NumberDictionary::kEntryValueIndex },
                                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                                {
                                    HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7
                                },
                            >(
                                element_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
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
                // Typed elements cannot be created using an object literal.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS | PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS | NO_ELEMENTS => {
                // No contained objects, nothing to do.
            }
            _ => {}
        }
        MaybeHandle::<JSObject>::new_T_39::<JSObject>(copy)
    }
}

impl JSObjectWalkVisitor<AllocationSiteUsageContext> {
    #[inline]
    pub unsafe fn local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_1eb10(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        value: Handle<JSObject>,
    ) -> MaybeHandle<JSObject> {
        // Dont create allocation sites for nested object literals
        if !IsJSArray_Tagged_HeapObject(value.internal_op_deref_const_a21ff().base) {
            return Self::local_StructureWalk_Handle_JSObject_6fc2e(this, value);
        }
        DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(AllocationSiteUsageContext::EnterNewScope(
            Self::site_context(this),
        ));
        let copy_of_value = Self::local_StructureWalk_Handle_JSObject_6fc2e(this, value);
        copy_of_value
    }

    pub unsafe fn local_StructureWalk_Handle_JSObject_6fc2e(
        this: *mut Self,
        object: Handle<JSObject>,
    ) -> MaybeHandle<JSObject> {
        let isolate = Self::isolate(this);
        let copying = AllocationSiteUsageContext::kCopying;
        let check = StackLimitCheck::new(isolate);
        if check.HasOverflowed() {
            Isolate::StackOverflow(isolate);
            return MaybeHandle::<JSObject>::new();
        }
        if Map::is_deprecated(
            HeapObject::map(object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
        ) {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::boilerplate_migration_access(isolate)));
            JSObject::MigrateInstance(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(object));
        }
        // JSFunction objects are not allowed to be in normal boilerplates at all.
        let mut site_to_pass = DirectHandle::<AllocationSite>::new();
        if AllocationSiteUsageContext::ShouldTrackAllocationSite(
            Self::site_context(this),
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
        ) {
            site_to_pass = AllocationSiteContext::current(Self::site_context(this) as *mut AllocationSiteContext);
        }
        let copy = Factory::CopyJSObjectWithAllocationSite(
            Isolate::factory(isolate),
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
            site_to_pass,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !IsJSArray_Tagged_HeapObject(copy.internal_op_deref_const_a21ff().base) {
            if JSReceiver::HasFastProperties(copy.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver) {
                let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                    Map::instance_descriptors(
                        HeapObject::map(copy.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                            .op_arrow(),
                    ),
                    isolate,
                );
                let mut range_1 = Map::IterateOwnDescriptors(
                    HeapObject::map(copy.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject).op_arrow(),
                );
                let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                let end_1 = InternalIndex_Range::end(&raw mut range_1);
                while begin_1.op_ne(end_1) {
                    let i = InternalIndex::op_deref(&raw mut begin_1);
                    let details = DescriptorArray::GetDetails(
                        descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        i,
                    );
                    let index = FieldIndex::ForDetails(
                        HeapObject::map(copy.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                        details,
                    );
                    let raw = JSObject::RawFastPropertyAt(copy.internal_op_arrow_const_e867b().op_arrow(), index).base;
                    if IsJSObject(raw) {
                        let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                raw,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_1eb10(
                            this,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                            value,
                        )
                        .internal_To_T_const_80_722a3(&raw mut value)
                        {
                            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            JSObject::FastPropertyAtPut(
                                copy.internal_op_arrow_const_e867b().op_arrow(),
                                index,
                                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                                UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().IsDouble() {
                        let mut value: Handle_d16d = if IsUninitializedHeapNumber(raw) {
                            Handle_d16d::new_T_172::<UninitializedHeapNumber>(
                                FactoryBase::<Factory>::NewUninitializedHeapNumber_0(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            )
                        } else {
                            let bits = HeapNumber::value_as_bits(
                                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                                    raw,
                                    SourceLocation::CurrentIfDebug(),
                                )
                                .op_arrow(),
                            );
                            Handle_d16d::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumberFromBits::<0>(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                bits,
                            ))
                        };
                        JSObject::FastPropertyAtPut(
                            copy.internal_op_arrow_const_e867b().op_arrow(),
                            index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_693fd().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                    InternalIndex::op_inc(&raw mut begin_1);
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by DeepWalk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::MigrateInstance.
                let dict = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
                    JSReceiver::property_dictionary(
                        copy.internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    ),
                    isolate,
                );
                let key_indices =
                    BaseNameDictionary::<NameDictionary, NameDictionaryShape>::IterationIndices(isolate, dict);
                let key_indices_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        key_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                    ));
                for i in 0..key_indices_len {
                    let key_index =
                        InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            key_indices.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        )) as usize);
                    let raw = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dict.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        key_index,
                    );
                    if !IsJSObject(raw) {
                        continue;
                    }
                    let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                            raw,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_1eb10(
                        this,
                        DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                        value,
                    )
                    .internal_To_T_const_80_722a3(&raw mut value)
                    {
                        return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                    }
                    if copying {
                        Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                            { NameDictionary::kEntryValueIndex },
                            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                        >(
                            dict.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            key_index,
                            Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                JSObject::elements(copy.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )) == 0
            {
                return MaybeHandle::<JSObject>::new_T_39::<JSObject>(copy);
            }
        }
        // Deep copy own elements.
        match JSObject::GetElementsKind(copy.internal_op_arrow_const_e867b().op_arrow()) {
            PACKED_ELEMENTS
            | PACKED_FROZEN_ELEMENTS
            | PACKED_SEALED_ELEMENTS
            | PACKED_NONEXTENSIBLE_ELEMENTS
            | HOLEY_FROZEN_ELEMENTS
            | HOLEY_SEALED_ELEMENTS
            | HOLEY_NONEXTENSIBLE_ELEMENTS
            | HOLEY_ELEMENTS => {
                let elements = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
                        JSObject::elements(copy.internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let elements_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                    ));
                if !HeapObject::map(elements.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .base
                    .base
                    .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base)
                {
                    for i in 0..elements_len {
                        let raw = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        );
                        if !IsJSObject(raw) {
                            continue;
                        }
                        let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                raw,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_1eb10(
                            this,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                            value,
                        )
                        .internal_To_T_const_80_722a3(&raw mut value)
                        {
                            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut TaggedArrayBase_FixedArray_Object,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
                                kDefaultMode,
                            );
                        }
                    }
                }
            }
            DICTIONARY_ELEMENTS => {
                let element_dictionary = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
                    JSObject::element_dictionary(copy.internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
                let mut range_2 = HashTableBase::IterateEntries(
                    element_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
                );
                let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
                let end_2 = InternalIndex_Range::end(&raw mut range_2);
                while begin_2.op_ne(end_2) {
                    'next: {
                        let i = InternalIndex::op_deref(&raw mut begin_2);
                        let raw = Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
                            { NumberDictionary::kEntryValueIndex },
                            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                            {
                                HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7
                            },
                        >(
                            element_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            i,
                        );
                        if !IsJSObject(raw) {
                            break 'next;
                        }
                        let mut value = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                                raw,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            isolate,
                        );
                        if !Self::local_VisitElementOrProperty_DirectHandle_JSObject_Handle_JSObject_1eb10(
                            this,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(copy),
                            value,
                        )
                        .internal_To_T_const_80_722a3(&raw mut value)
                        {
                            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                        }
                        if copying {
                            Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                                { NumberDictionary::kEntryValueIndex },
                                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                                {
                                    HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7
                                },
                            >(
                                element_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                                i,
                                Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_a21ff().base.base),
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
                // Typed elements cannot be created using an object literal.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            PACKED_SMI_ELEMENTS | HOLEY_SMI_ELEMENTS | PACKED_DOUBLE_ELEMENTS | HOLEY_DOUBLE_ELEMENTS | NO_ELEMENTS => {
                // No contained objects, nothing to do.
            }
            _ => {}
        }
        MaybeHandle::<JSObject>::new_T_39::<JSObject>(copy)
    }
}

/// AllocationSiteCreationContext aids in the creation of AllocationSites to
/// accompany object literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCreationContext {
    pub base: AllocationSiteContext,
}

impl AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { base: AllocationSiteContext::new(isolate) } }

    #[inline]
    pub unsafe fn EnterNewScope(this: *mut Self) -> Handle<AllocationSite> {
        let scope_site: Handle<AllocationSite>;
        if AllocationSiteContext::top(this as *mut AllocationSiteContext).is_null() {
            // We are creating the top level AllocationSite as opposed to a nested
            // AllocationSite.
            AllocationSiteContext::InitializeTraversal(
                this as *mut AllocationSiteContext,
                Factory::NewAllocationSite(Isolate::factory(AllocationSiteContext::isolate(
                    this as *mut AllocationSiteContext,
                ))),
            );
            scope_site = Handle::<AllocationSite>::internal_new_T_Isolate_ptr_8d6f3(
                AllocationSiteContext::top(this as *mut AllocationSiteContext).internal_op_deref_const_6bcd5(),
                AllocationSiteContext::isolate(this as *mut AllocationSiteContext),
            );
            if FlagValues::trace_creation_allocation_sites.to_bool() {
                PrintF(
                    c"*** Creating top level AllocationSite %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(scope_site.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                            as *mut rt::c_void
                    ),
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
                                .internal_op_arrow_const_e867b()
                                .op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(
                            AllocationSiteContext::current(this as *mut AllocationSiteContext)
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(scope_site.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                            as *mut rt::c_void
                    ),
                );
            }
            AllocationSite::set_nested_site(
                AllocationSiteContext::current(this as *mut AllocationSiteContext)
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                Tagged_Union_Smi_AllocationSite::internal_new_T_674_97d97::<AllocationSite>(
                    scope_site.internal_op_deref_const_a21ff(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            AllocationSiteContext::update_current_site(
                this as *mut AllocationSiteContext,
                scope_site.internal_op_deref_const_a21ff(),
            );
        }
        scope_site
    }

    #[inline]
    pub unsafe fn ExitScope(this: *mut Self, scope_site: DirectHandle<AllocationSite>, object: DirectHandle<JSObject>) {
        if object.is_null() {
            return;
        }
        AllocationSite::set_boilerplate(
            scope_site.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            object.internal_op_deref_const_6bcd5(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        if FlagValues::trace_creation_allocation_sites.to_bool() {
            let top_level = !scope_site.is_null()
                && AllocationSiteContext::top(this as *mut AllocationSiteContext)
                    .is_identical_to_711::<AllocationSite>(scope_site);
            if top_level {
                PrintF(
                    c"*** Setting AllocationSite %p transition_info %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(
                            scope_site.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void
                    ),
                );
            } else {
                PrintF(
                    c"*** Setting AllocationSite (%p, %p) transition_info %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(
                            AllocationSiteContext::top(this as *mut AllocationSiteContext)
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(
                            scope_site.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ) as *mut rt::c_void
                    ),
                );
            }
        }
    }

    pub const kCopying: bool = false;
}

pub unsafe fn DeepWalk(
    object: Handle<JSObject>,
    site_context: *mut AllocationSiteCreationContext,
) -> MaybeDirectHandle<JSObject> {
    let mut v = JSObjectWalkVisitor::<AllocationSiteCreationContext>::new(site_context);
    let result = MaybeDirectHandle::<JSObject>::internal_new_T_271_1b3f5(JSObjectWalkVisitor::<
        AllocationSiteCreationContext,
    >::local_StructureWalk_Handle_JSObject_fb19c(
        &raw mut v, object
    ));
    result
}

pub unsafe fn DeepCopy(
    object: Handle<JSObject>,
    site_context: *mut AllocationSiteUsageContext,
) -> MaybeDirectHandle<JSObject> {
    let mut v = JSObjectWalkVisitor::<AllocationSiteUsageContext>::new(site_context);
    let copy = MaybeDirectHandle::<JSObject>::internal_new_T_271_1b3f5(
        JSObjectWalkVisitor::<AllocationSiteUsageContext>::local_StructureWalk_Handle_JSObject_6fc2e(
            &raw mut v, object,
        ),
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
        description: Handle<HeapObject>,
        flags: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject> {
        let object_boilerplate_description = internal_Cast_T_SourceLocation_520_d4b93::<
            HeapObject,
            ObjectBoilerplateDescription,
        >(description, SourceLocation::CurrentIfDebug());
        CreateObjectLiteral(
            isolate,
            DirectHandle::<ObjectBoilerplateDescription>::internal_new_T_674_f08ef(object_boilerplate_description),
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
        description: Handle<HeapObject>,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject> {
        let array_boilerplate_description = internal_Cast_T_SourceLocation_520_d4b93::<
            HeapObject,
            ArrayBoilerplateDescription,
        >(description, SourceLocation::CurrentIfDebug());
        CreateArrayLiteral(
            isolate,
            DirectHandle::<ArrayBoilerplateDescription>::internal_new_T_674_f08ef(array_boilerplate_description),
            allocation,
        )
    }
}

pub unsafe fn CreateObjectLiteralWithNullProto(
    isolate: *mut Isolate,
    object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    flags: i32,
    allocation: AllocationType,
) -> Handle<JSObject> {
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let use_fast_elements = (flags & ObjectLiteral::kFastElements as i32) != 0;
    let number_of_properties = ObjectBoilerplateDescription::backing_store_size(
        object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    // Ignoring number_of_properties for force dictionary map with
    // __proto__:null.
    let map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
        Context::slow_object_with_null_prototype_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
        ),
        isolate,
    );
    let boilerplate = Factory::NewFastOrSlowJSObjectFromMap_i32(
        Isolate::factory(isolate),
        map,
        number_of_properties,
        allocation,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    );
    // Normalize the elements of the boilerplate to save space if needed.
    if !use_fast_elements {
        JSObject::NormalizeElements(isolate, DirectHandle::<JSObject>::internal_new_T_674_f08ef(boilerplate));
    }
    // TODO(leszeks): This path could be faster, e.g. we could populate the
    // property dictionary directly.
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    for index in 0..length {
        let key = DirectHandle::<Union_Smi_d88a>::internal_new_T_Isolate_ptr_654e3(
            ObjectBoilerplateDescription::name(
                object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
            ),
            isolate,
        );
        let mut value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::value(
                object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
            ),
            isolate,
        );
        let mut ho_value = DirectHandle::<HeapObject>::new();
        if TryCast_HeapObject_Object_DirectHandle(value, &raw mut ho_value) {
            let mut array_desc = DirectHandle::<ArrayBoilerplateDescription>::new();
            if TryCast_55aa(ho_value, &raw mut array_desc) {
                value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(CreateArrayLiteral(
                    isolate, array_desc, allocation,
                ));
            } else {
                let mut obj_desc = DirectHandle::<ObjectBoilerplateDescription>::new();
                if TryCast_148a(ho_value, &raw mut obj_desc) {
                    value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(CreateObjectLiteral(
                        isolate,
                        obj_desc,
                        ObjectBoilerplateDescription::flags(
                            obj_desc.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        allocation,
                    ));
                }
            }
        }
        let mut element_index: u32 = 0;
        if Object::ToArrayIndex(key.internal_op_deref_const_8c205().base, &raw mut element_index) {
            // Array index (uint32).
            JSObject::SetOwnElementIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(boilerplate),
                element_index as usize,
                value,
                NONE,
            )
            .Check();
        } else {
            let name =
                DirectHandle::<String_>::new_T_669::<InternalizedString>(internal_Cast_T_SourceLocation_520_cef79::<
                    Union_Smi_d88a,
                    InternalizedString,
                >(
                    key, SourceLocation::CurrentIfDebug()
                ));
            JSObject::SetOwnPropertyIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(boilerplate),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                value,
                NONE,
            )
            .Check();
        }
    }
    boilerplate
}

/// Helper class for iterating an ObjectBoilerplateDescription for use with
/// JSDataObjectBuilder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionIterator {
    pub object_boilerplate_description_: DirectHandle<ObjectBoilerplateDescription>,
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
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_Handle_Object_4::base_dtor_3888b(&raw mut (*this).materialized_values_);
    }

    pub const kMayHaveDuplicateKeys: bool = false;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
        isolate: *mut Isolate,
        allocation: AllocationType,
    ) {
        (*this).object_boilerplate_description_ = object_boilerplate_description;
        (*this).isolate_ = isolate;
        (*this).allocation_ = allocation;
        (*this).i_ = 0;
        (*this).start_ = 0;
        (*this).length_ = ObjectBoilerplateDescription::boilerplate_properties_count(
            (*this).object_boilerplate_description_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        (*this).materialized_values_ = rt::zeroed!(SmallVector_Handle_Object_4);
        SmallVector_Handle_Object_4::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).materialized_values_);
        while (*this).i_ < (*this).length_ {
            if IsInternalizedString(
                ObjectBoilerplateDescription::name(
                    object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
    pub unsafe fn GetKey(this: *mut Self) -> Handle<InternalizedString> {
        internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
            internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_d88a, InternalizedString>(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).i_,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        )
    }

    #[inline]
    pub unsafe fn GetValue(this: *mut Self, will_revisit: bool) -> Handle<Object> {
        let mut value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::value(
                (*this).object_boilerplate_description_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).i_,
            ),
            (*this).isolate_,
        );
        let mut ho_value = Handle::<HeapObject>::new();
        if TryCast_HeapObject_Object_Handle(value, &raw mut ho_value) {
            let mut array_desc = Handle::<ArrayBoilerplateDescription>::new();
            if TryCast_0db3(ho_value, &raw mut array_desc) {
                value = Handle::<Object>::new_T_172::<JSObject>(CreateArrayLiteral(
                    (*this).isolate_,
                    DirectHandle::<ArrayBoilerplateDescription>::internal_new_T_674_f08ef(array_desc),
                    (*this).allocation_,
                ));
                if will_revisit {
                    SmallVector_Handle_Object_4::push_back(&raw mut (*this).materialized_values_, value);
                }
            } else {
                let mut obj_desc = Handle::<ObjectBoilerplateDescription>::new();
                if TryCast_d742(ho_value, &raw mut obj_desc) {
                    value = Handle::<Object>::new_T_172::<JSObject>(CreateObjectLiteral(
                        (*this).isolate_,
                        DirectHandle::<ObjectBoilerplateDescription>::internal_new_T_674_f08ef(obj_desc),
                        ObjectBoilerplateDescription::flags(obj_desc.internal_op_arrow_const_e867b().op_arrow()),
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
                    (*this).object_boilerplate_description_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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

/// Helper class for revisiting values already iterated by this iterator, in
/// particular avoiding re-materialising nested values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionIterator_RevisitValueIterator {
    pub object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    pub materialized_values_it: *mut Handle<Object>,
    pub materialized_values_end: *mut Handle<Object>,
    pub isolate: *mut Isolate,
    pub i: i32,
    pub length: i32,
}

impl ObjectBoilerplateDescriptionIterator_RevisitValueIterator {
    #[inline]
    pub unsafe fn GetNext(this: *mut Self) -> Tagged_Object {
        let mut value = ObjectBoilerplateDescription::value(
            (*this).object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).i,
        );
        // Potentially re-use an already materialized value.
        if IsArrayBoilerplateDescription(value) || IsObjectBoilerplateDescription(value) {
            let _cmp = CmpLTImpl_09e0((*this).materialized_values_it, (*this).materialized_values_end);
            rt::check!(_cmp, V8_Fatal, c"materialized_values_it < materialized_values_end");
            let v_1 = (*this).materialized_values_it;
            (*this).materialized_values_it = v_1.add(1);
            value = (*v_1).internal_op_deref_const_2e33d();
        }
        // Advance to the next string name.
        (*this).i = (*this).i.wrapping_add(1);
        while (*this).i < (*this).length {
            if IsInternalizedString(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
            v_1.object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        v_1
    }
}

pub unsafe fn CreateObjectLiteral(
    isolate: *mut Isolate,
    object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    flags: i32,
    allocation: AllocationType,
) -> Handle<JSObject> {
    DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let has_null_prototype = (flags & ObjectLiteral::kHasNullPrototype as i32) != 0;
    if has_null_prototype {
        return CreateObjectLiteralWithNullProto(isolate, object_boilerplate_description, flags, allocation);
    }
    // Fast path using manual elements initialisation and JSDataObjectBuilder.

    let use_fast_elements = (flags & ObjectLiteral::kFastElements as i32) != 0;
    let number_of_properties = ObjectBoilerplateDescription::backing_store_size(
        object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    // First iterate to count the elements and find the max element index.
    // TODO(leszeks): We could already at parse-time figure out if there are any
    // elements and avoid this step.
    let mut element_count: i32 = 0;
    let mut max_element_index: u32 = 0;
    for i in 0..length {
        let mut element_index: u32 = 0;
        if Object::ToArrayIndex(
            ObjectBoilerplateDescription::name(
                object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
            )
            .base,
            &raw mut element_index,
        ) {
            element_count = element_count.wrapping_add(1);
            if element_index > max_element_index {
                max_element_index = element_index;
            }
        }
    }
    // Then allocate the appropriate element container.
    let elements: DirectHandle<FixedArray>;
    let elements_kind: ElementsKind;
    if use_fast_elements {
        elements_kind = HOLEY_ELEMENTS;
        if element_count > 0 {
            elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    max_element_index.wrapping_add(1),
                    allocation_type::kYoung,
                ),
            );
        } else {
            elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
    } else {
        elements_kind = DICTIONARY_ELEMENTS;
        elements = DirectHandle::<FixedArray>::internal_new_T_674_84c5b::<NumberDictionary>(HashTable::<NumberDictionary, NumberDictionaryShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__9ffc1(isolate, element_count as u32, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
    }
    // Fill the element container with values.
    for i in 0..length {
        let mut element_index: u32 = 0;
        if !Object::ToArrayIndex(
            ObjectBoilerplateDescription::name(
                object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
            )
            .base,
            &raw mut element_index,
        ) {
            continue;
        }
        let mut value = direct_handle_Object(
            ObjectBoilerplateDescription::value(
                object_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
            ),
            isolate,
        );
        let mut ho_value = DirectHandle::<HeapObject>::new();
        if TryCast_HeapObject_Object_DirectHandle(value, &raw mut ho_value) {
            let mut array_desc = DirectHandle::<ArrayBoilerplateDescription>::new();
            if TryCast_55aa(ho_value, &raw mut array_desc) {
                value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(CreateArrayLiteral(
                    isolate, array_desc, allocation,
                ));
            } else {
                let mut obj_desc = DirectHandle::<ObjectBoilerplateDescription>::new();
                if TryCast_148a(ho_value, &raw mut obj_desc) {
                    value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(CreateObjectLiteral(
                        isolate,
                        obj_desc,
                        ObjectBoilerplateDescription::flags(
                            obj_desc.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        allocation,
                    ));
                }
            }
        }
        if use_fast_elements {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                element_index,
                value.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
        } else {
            let dict = internal_Cast_T_SourceLocation_520_cef79::<FixedArray, NumberDictionary>(
                elements,
                SourceLocation::CurrentIfDebug(),
            );
            let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
                property_kind::kData,
                NONE,
                property_constness::kConst,
                0,
            );
            Dictionary::<NumberDictionary, NumberDictionaryShape>::UncheckedAdd_Isolate_DirectHandle(
                isolate,
                dict,
                element_index,
                value,
                details,
            );
        }
    }
    if !use_fast_elements {
        let dict = internal_Cast_T_SourceLocation_520_cef79::<FixedArray, NumberDictionary>(
            elements,
            SourceLocation::CurrentIfDebug(),
        );
        HashTableBase::SetInitialNumberOfElements(
            dict.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase,
            element_count,
        );
        NumberDictionary::UpdateMaxNumberKey(
            dict.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            max_element_index,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Handle::<JSObject>::null()),
        );
    }
    // Finally, use JSDataObjectBuilder to build the object itself.
    rt::local!(builder, JSDataObjectBuilder);
    JSDataObjectBuilder::ctor(
        builder,
        isolate,
        elements_kind,
        number_of_properties,
        DirectHandle::<Map>::new(),
        JSDataObjectBuilder::kNormalHeapNumbers,
    );
    {
        rt::temp!(t_1, ObjectBoilerplateDescriptionIterator);
        ObjectBoilerplateDescriptionIterator::ctor(t_1.p(), object_boilerplate_description, isolate, allocation);
        JSDataObjectBuilder::BuildFromIterator_8e13(
            builder,
            t_1.live(),
            MaybeDirectHandle::<FixedArrayBase>::new_T_259::<FixedArray>(elements),
        )
    }
}

pub unsafe fn CreateArrayLiteral(
    isolate: *mut Isolate,
    array_boilerplate_description: DirectHandle<ArrayBoilerplateDescription>,
    allocation: AllocationType,
) -> Handle<JSObject> {
    let constant_elements_kind = ArrayBoilerplateDescription::elements_kind(
        array_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    let constant_elements_values = Handle::<FixedArrayBase>::internal_new_T_Isolate_ptr_8d6f3(
        ArrayBoilerplateDescription::constant_elements(
            array_boilerplate_description.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        isolate,
    );
    // Create the JSArray.
    let copied_elements_values: Handle<FixedArrayBase>;
    if IsDoubleElementsKind(constant_elements_kind) {
        copied_elements_values =
            Handle::<FixedArrayBase>::new_T_172::<FixedDoubleArray>(Factory::CopyFixedDoubleArray(
                Isolate::factory(isolate),
                internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedDoubleArray>(
                    constant_elements_values,
                    SourceLocation::CurrentIfDebug(),
                ),
            ));
    } else {
        let is_cow =
            HeapObject::map(constant_elements_values.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .base
                .base
                .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map().base.base.base);
        if is_cow {
            copied_elements_values = constant_elements_values;
        } else {
            let fixed_array_values = internal_Cast_T_SourceLocation_520_d4b93::<FixedArrayBase, FixedArray>(
                constant_elements_values,
                SourceLocation::CurrentIfDebug(),
            );
            let fixed_array_values_copy = Factory::CopyFixedArray(Isolate::factory(isolate), fixed_array_values);
            copied_elements_values = Handle::<FixedArrayBase>::new_T_172::<FixedArray>(fixed_array_values_copy);
            let fixed_array_values_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    fixed_array_values.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                ));
            for i in 0..fixed_array_values_len {
                let value = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    fixed_array_values_copy.internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                let mut value_heap_object = Tagged_HeapObject::new();
                if !value.base.GetHeapObject_Isolate_ptr_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(isolate, &raw mut value_heap_object) {
                    continue;
                }
                if IsAnyHole_Tagged_HeapObject(value_heap_object) {
                    continue;
                }
                if IsArrayBoilerplateDescription_Tagged_HeapObject(value_heap_object) {
                    let _sub_scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate = DirectHandle::<ArrayBoilerplateDescription>::internal_new_T_Isolate_ptr_439a9(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayBoilerplateDescription>(
                            value_heap_object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(CreateArrayLiteral(
                        isolate,
                        boilerplate,
                        allocation,
                    ));
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        fixed_array_values_copy.internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                } else if IsObjectBoilerplateDescription_Tagged_HeapObject(value_heap_object) {
                    let _sub_scope_2 = rt::scoped(HandleScope::new(isolate));
                    let boilerplate = DirectHandle::<ObjectBoilerplateDescription>::internal_new_T_Isolate_ptr_439a9(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectBoilerplateDescription>(
                            value_heap_object,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(CreateObjectLiteral(
                        isolate,
                        boilerplate,
                        ObjectBoilerplateDescription::flags(
                            boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        allocation,
                    ));
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        fixed_array_values_copy.internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base),
                        kDefaultMode,
                    );
                }
            }
        }
    }
    Handle::<JSObject>::new_T_172::<JSArray>(Factory::NewJSArrayWithElements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::internal_new_T_674_f08ef(copied_elements_values),
        constant_elements_kind,
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            copied_elements_values.internal_op_arrow_const_e867b().op_arrow(),
        )),
        allocation,
    ))
}

pub unsafe fn CreateLiteralWithoutAllocationSite_ArrayLiteralHelper(
    isolate: *mut Isolate,
    description: Handle<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    MaybeDirectHandle::<JSObject>::new_T_263::<JSObject>(ArrayLiteralHelper::Create(
        isolate,
        description,
        flags,
        allocation_type::kYoung,
    ))
}

pub unsafe fn CreateLiteralWithoutAllocationSite_ObjectLiteralHelper(
    isolate: *mut Isolate,
    description: Handle<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    MaybeDirectHandle::<JSObject>::new_T_263::<JSObject>(ObjectLiteralHelper::Create(
        isolate,
        description,
        flags,
        allocation_type::kYoung,
    ))
}

pub unsafe fn CreateLiteral_ArrayLiteralHelper(
    isolate: *mut Isolate,
    maybe_vector: Handle<HeapObject>,
    literals_index: i32,
    description: Handle<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    if !IsFeedbackVector_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        return CreateLiteralWithoutAllocationSite_ArrayLiteralHelper(isolate, description, flags);
    }
    let vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
        maybe_vector,
        SourceLocation::CurrentIfDebug(),
    );
    let literals_slot = FeedbackVector::ToSlot(literals_index as isize);
    let _cmp = CmpLTImpl_i32_u32(
        literals_slot.ToInt(),
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
            vector.internal_op_arrow_const_e867b().op_arrow(),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"literals_slot.ToInt() < vector->length().value()");
    let literal_site = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(
            FeedbackVector::Get(vector.internal_op_arrow_const_e867b().op_arrow(), literals_slot),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let site: Handle<AllocationSite>;
    let boilerplate: Handle<JSObject>;
    if HasBoilerplate(DirectHandle::<Object>::internal_new_T_674_f08ef(literal_site)) {
        site = internal_Cast_T_SourceLocation_520_d4b93::<Object, AllocationSite>(
            literal_site,
            SourceLocation::CurrentIfDebug(),
        );
        boilerplate = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
            AllocationSite::boilerplate(site.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    } else {
        // Eagerly create AllocationSites for literals that contain an Array.
        let needs_initial_allocation_site = (flags & AggregateLiteral::kNeedsInitialAllocationSite as i32) != 0;
        if !needs_initial_allocation_site && IsUninitializedLiteralSite(literal_site.internal_op_deref_const_2e33d()) {
            PreInitializeLiteralSite(DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef(vector), literals_slot);
            return CreateLiteralWithoutAllocationSite_ArrayLiteralHelper(isolate, description, flags);
        } else {
            boilerplate = ArrayLiteralHelper::Create(isolate, description, flags, allocation_type::kOld);
        }
        // Install AllocationSite objects.
        let mut creation_context = AllocationSiteCreationContext::new(isolate);
        site = AllocationSiteCreationContext::EnterNewScope(&raw mut creation_context);
        if DeepWalk(boilerplate, &raw mut creation_context).IsEmpty() {
            return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
        }
        AllocationSiteCreationContext::ExitScope(
            &raw mut creation_context,
            DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(site),
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(boilerplate),
        );
        FeedbackVector::SynchronizedSet(
            vector.internal_op_arrow_const_e867b().op_arrow(),
            literals_slot,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<AllocationSite>(site.internal_op_deref_const_a21ff()),
            UPDATE_WRITE_BARRIER,
        );
    }
    let track_allocation_site = (flags & AggregateLiteral::kDisableAllocationSiteTracking as i32) == 0;
    // Copy the existing boilerplate.
    let mut usage_context = AllocationSiteUsageContext::new(isolate, site, track_allocation_site);
    AllocationSiteUsageContext::EnterNewScope(&raw mut usage_context);
    let copy = DeepCopy(boilerplate, &raw mut usage_context);
    copy
}

pub unsafe fn CreateLiteral_ObjectLiteralHelper(
    isolate: *mut Isolate,
    maybe_vector: Handle<HeapObject>,
    literals_index: i32,
    description: Handle<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject> {
    if !IsFeedbackVector_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        return CreateLiteralWithoutAllocationSite_ObjectLiteralHelper(isolate, description, flags);
    }
    let vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
        maybe_vector,
        SourceLocation::CurrentIfDebug(),
    );
    let literals_slot = FeedbackVector::ToSlot(literals_index as isize);
    let _cmp = CmpLTImpl_i32_u32(
        literals_slot.ToInt(),
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
            vector.internal_op_arrow_const_e867b().op_arrow(),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"literals_slot.ToInt() < vector->length().value()");
    let literal_site = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(
            FeedbackVector::Get(vector.internal_op_arrow_const_e867b().op_arrow(), literals_slot),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let site: Handle<AllocationSite>;
    let boilerplate: Handle<JSObject>;
    if HasBoilerplate(DirectHandle::<Object>::internal_new_T_674_f08ef(literal_site)) {
        site = internal_Cast_T_SourceLocation_520_d4b93::<Object, AllocationSite>(
            literal_site,
            SourceLocation::CurrentIfDebug(),
        );
        boilerplate = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(
            AllocationSite::boilerplate(site.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    } else {
        // Eagerly create AllocationSites for literals that contain an Array.
        let needs_initial_allocation_site = (flags & AggregateLiteral::kNeedsInitialAllocationSite as i32) != 0;
        if !needs_initial_allocation_site && IsUninitializedLiteralSite(literal_site.internal_op_deref_const_2e33d()) {
            PreInitializeLiteralSite(DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef(vector), literals_slot);
            return CreateLiteralWithoutAllocationSite_ObjectLiteralHelper(isolate, description, flags);
        } else {
            boilerplate = ObjectLiteralHelper::Create(isolate, description, flags, allocation_type::kOld);
        }
        // Install AllocationSite objects.
        let mut creation_context = AllocationSiteCreationContext::new(isolate);
        site = AllocationSiteCreationContext::EnterNewScope(&raw mut creation_context);
        if DeepWalk(boilerplate, &raw mut creation_context).IsEmpty() {
            return MaybeDirectHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
        }
        AllocationSiteCreationContext::ExitScope(
            &raw mut creation_context,
            DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(site),
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(boilerplate),
        );
        FeedbackVector::SynchronizedSet(
            vector.internal_op_arrow_const_e867b().op_arrow(),
            literals_slot,
            Tagged_MaybeObject::internal_new_T_674_e6ea9::<AllocationSite>(site.internal_op_deref_const_a21ff()),
            UPDATE_WRITE_BARRIER,
        );
    }
    let track_allocation_site = (flags & AggregateLiteral::kDisableAllocationSiteTracking as i32) == 0;
    // Copy the existing boilerplate.
    let mut usage_context = AllocationSiteUsageContext::new(isolate, site, track_allocation_site);
    AllocationSiteUsageContext::EnterNewScope(&raw mut usage_context);
    let copy = DeepCopy(boilerplate, &raw mut usage_context);
    copy
}

pub unsafe fn InstantiateIfSharedFunctionInfo(
    context: DirectHandle<Context>,
    isolate: *mut Isolate,
    js_proto: DirectHandle<JSObject>,
    mut value: DirectHandle<Object>,
    feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
    object_boilerplate_description: Handle<ObjectBoilerplateDescription>,
    start_slot: i32,
    current_slot: *mut i32,
) -> DirectHandle<Object> {
    let mut shared = DirectHandle::<SharedFunctionInfo>::new();
    if !TryCast_4502(value, &raw mut shared) {
        return value;
    }
    if !(*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool()
        || !base_IsInRange_T_T_T_20_45e13(*current_slot, 0, kMaxUInt16)
    {
        let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
            TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                feedback_cell_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_ebc1,
                *current_slot as u32,
            ),
            isolate,
        );
        {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(t_1, isolate, shared, context);
            value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_allocation_type(
                    Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                    allocation_type::kYoung,
                ),
            ));
        }
        *current_slot = (*current_slot).wrapping_add(1);
        return value;
    }
    let proto_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
        HeapObject::map(js_proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    let mut closure_info = internal_Tagged_c3d49::<PrototypeSharedClosureInfo, Tagged_HeapObject>::new();
    if Map::TryGetPrototypeSharedClosureInfo(
        proto_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw mut closure_info,
    ) {
        // We already have closure infos on this prototype, this means we
        // already called SetPrototypeProperties on it and some closures were
        // set up. We can only take the lazy closure path if the context
        // is the same.
        if PrototypeSharedClosureInfo::context(closure_info.op_arrow())
            .base
            .base
            .op_eq::<1>(context.internal_op_deref_const_6bcd5().base.base)
            && object_boilerplate_description
                .internal_op_deref_const_a21ff()
                .base
                .base
                .op_eq::<1>(PrototypeSharedClosureInfo::boilerplate_description(closure_info.op_arrow()).base.base)
        {
            // fast path
            SharedFunctionInfo::set_feedback_slot(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *current_slot as u16,
            );
        } else {
            // not lazy allocation
            let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
                TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                    feedback_cell_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ebc1,
                    *current_slot as u32,
                ),
                isolate,
            );
            {
                rt::local!(t_2, Factory_JSFunctionBuilder);
                Factory_JSFunctionBuilder::ctor(t_2, isolate, shared, context);
                value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(
                    Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_allocation_type(
                        Factory_JSFunctionBuilder::set_feedback_cell(t_2, feedback_cell),
                        allocation_type::kYoung,
                    )),
                );
            }
        }
    } else {
        // We do not have closure_info
        let val = Factory::NewPrototypeSharedClosureInfo(
            Isolate::factory(isolate),
            DirectHandle::<ObjectBoilerplateDescription>::internal_new_T_674_f08ef(object_boilerplate_description),
            context,
            feedback_cell_array,
        )
        .internal_op_deref_const_6bcd5();
        Map::SetPrototypeSharedClosureInfo(proto_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), val);
        SharedFunctionInfo::set_feedback_slot(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            *current_slot as u16,
        );
    }
    *current_slot = (*current_slot).wrapping_add(1);
    value
}

pub unsafe fn Runtime_CreateObjectLiteral(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateObjectLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateObjectLiteral(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = args.at::<HeapObject>(0);
    let literals_index = args.tagged_index_value_at(1);
    let description = args.at::<ObjectBoilerplateDescription>(2);
    let flags = args.smi_value_at(3);
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !CreateLiteral_ObjectLiteralHelper(
        isolate,
        maybe_vector,
        literals_index,
        Handle::<HeapObject>::new_T_172::<ObjectBoilerplateDescription>(description),
        flags,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn SetPrototypePropertiesSlow(
    isolate: *mut Isolate,
    context: DirectHandle<Context>,
    obj: DirectHandle<JSAny>,
    object_boilerplate_description: Handle<ObjectBoilerplateDescription>,
    feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
    current_slot: *mut i32,
    start_index: i32,
) -> MaybeDirectHandle<Object> {
    let mut result = MaybeDirectHandle::<Object>::new();
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
    );
    for index in start_index..length {
        let mut proto = DirectHandle::<Object>::new();
        if !Runtime::GetObjectProperty(
            isolate,
            obj,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<JSAny>::new(),
            std::ptr::null_mut::<bool>(),
        )
        .internal_To_T_const_289_0bbc7(&raw mut proto)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::name(
                object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
                index,
            )
            .base,
            isolate,
        );
        let mut value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectBoilerplateDescription::value(
                object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
                index,
            ),
            isolate,
        );
        let mut shared = DirectHandle::<SharedFunctionInfo>::new();
        if TryCast_4502(value, &raw mut shared) {
            let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
                TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                    feedback_cell_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ebc1,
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
                value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(
                    Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_allocation_type(
                        Factory_JSFunctionBuilder::set_feedback_cell(t_2, feedback_cell),
                        allocation_type::kYoung,
                    )),
                );
            }
        }
        if Runtime::SetObjectProperty(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(proto, SourceLocation::CurrentIfDebug()),
            key,
            value,
            store_origin::kNamed,
            v8_Nothing_135_f3b17(),
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        result = MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
    }
    MaybeDirectHandle::<Object>::new_T_259::<Object>(result.ToHandleChecked())
}

pub unsafe fn IsDefaultFunctionPrototype(js_proto: DirectHandle<JSObject>, isolate: *mut Isolate) -> bool {
    // Object function prototype's map.
    let proto_map =
        HeapObject::map(js_proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    // Check that the prototype is a plain JSObject with no elements.
    if Map::instance_type(proto_map.op_arrow()) != instance_types::JS_OBJECT_TYPE {
        return false;
    }
    if JSObject::elements(js_proto.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        .base
        .base
        .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base.base)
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
        JSReceiver::property_dictionary(
            js_proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        )
        .op_arrow() as *const HashTableBase,
    ) != 1
    {
        return false;
    }
    if HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
        { NameDictionaryShape::kMatchNeedsHoleCheck },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
    >(
        JSReceiver::property_dictionary(
            js_proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        )
        .op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
        isolate,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_constructor_string_80644(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
    )
    .is_not_found()
    {
        return false;
    }
    // its prototype is the original and unmodified Object.prototype object.
    if HeapObject::map(Map::prototype(proto_map.op_arrow()).base.op_arrow())
        .base
        .base
        .op_ne::<1>(Isolate::object_function_prototype_map(isolate).internal_op_deref_const_a21ff().base.base)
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetPrototypeProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPrototypeProperties(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let obj = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0)); // acc JS Object
    let object_boilerplate_description = args.at::<ObjectBoilerplateDescription>(1);
    let feedback_cell_array =
        DirectHandle::<ClosureFeedbackCellArray>::internal_new_T_674_f08ef(args.at::<ClosureFeedbackCellArray>(2));
    let mut current_slot = args.smi_value_at(3);
    let start_slot = current_slot;
    // Proxy and any non-function not welcome
    if !IsJSFunction(obj.internal_op_deref_const_8c205().base) {
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return result.internal_op_deref_const_1a7e3();
    }
    let acc_fun = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSFunction>(obj, SourceLocation::CurrentIfDebug());
    if !JSFunction::has_prototype_slot(acc_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        || !JSFunction::has_prototype_property(acc_fun.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        let mut result_2 = DirectHandle::<Object>::new();
        let isolate_3 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result_2)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        return result_2.internal_op_deref_const_1a7e3();
    }
    let prototype = JSFunction::GetFunctionPrototype(isolate, acc_fun);
    if IsNull(prototype.internal_op_deref_const_1a7e3()) {
        let mut result_3 = DirectHandle::<Object>::new();
        let isolate_4 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result_3)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        return result_3.internal_op_deref_const_1a7e3();
    }
    let mut js_proto = DirectHandle::<JSObject>::new();
    if !TryCast_JSObject_Object_DirectHandle(prototype, &raw mut js_proto) {
        let mut result_4 = DirectHandle::<Object>::new();
        let isolate_5 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result_4)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        return result_4.internal_op_deref_const_1a7e3();
    }
    // Use the slow path for exotic receivers, interceptors, or access checks.
    let js_proto_map =
        HeapObject::map(js_proto.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    if IsCustomElementsReceiverMap(js_proto_map)
        || IsJSTypedArrayMap(js_proto_map)
        || Map::is_access_check_needed(js_proto_map.op_arrow())
        || Map::has_named_interceptor(js_proto_map.op_arrow())
        || Map::has_indexed_interceptor(js_proto_map.op_arrow())
        || !JSObject::IsExtensible(isolate, js_proto)
    {
        let mut result_5 = DirectHandle::<Object>::new();
        let isolate_6 = isolate;
        if !SetPrototypePropertiesSlow(
            isolate,
            context,
            obj,
            object_boilerplate_description,
            feedback_cell_array,
            &raw mut current_slot,
            0,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result_5)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
        return result_5.internal_op_deref_const_1a7e3();
    }
    let is_default_func_prototype = IsDefaultFunctionPrototype(js_proto, isolate);
    // It should now be safe to perform a fast merge
    let mut result = MaybeDirectHandle::<Object>::new();
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
    );
    if is_default_func_prototype {
        for index in 0..length {
            let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::name(
                    object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
                    index,
                )
                .base,
                isolate,
            );
            let mut value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::value(
                    object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
                    index,
                ),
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
            let name =
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(key, SourceLocation::CurrentIfDebug());
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(js_proto),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                LookupIterator::OWN,
            );
            if IsSharedFunctionInfo(value.internal_op_deref_const_1a7e3()) {
                let accessor_info = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(
                    Factory::lazy_closure_accessor(Isolate::factory(isolate)),
                );
                let isolate_7 = isolate;
                if JSObject::SetAccessor(
                    js_proto,
                    DirectHandle::<Name>::new_T_669::<String_>(name),
                    accessor_info,
                    NONE,
                )
                .IsEmpty()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
                    );
                }
            } else if Object::TransitionAndWriteDataProperty(
                it,
                value,
                NONE,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                store_origin::kNamed,
            )
            .v8_IsEmpty_const_ccf13()
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                );
            }
            result = MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
        }
    } else {
        // Make sure None of the keys we are writing to are setters/getters
        // TODO(rherouart): if prototype is empty we can skip these checks
        for index in 0..length {
            let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::name(
                    object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
                    index,
                )
                .base,
                isolate,
            );
            let mut value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescription::value(
                    object_boilerplate_description.internal_op_arrow_const_e867b().op_arrow(),
                    index,
                ),
                isolate,
            );
            rt::check!(IsName(key.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsName(*key)");
            rt::local!(lookup_key, PropertyKey);
            PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(js_proto),
                *lookup_key,
                LookupIterator::PROTOTYPE_CHAIN,
            );
            let it_state = LookupIterator::state(it);
            if it_state != LookupIterator::NOT_FOUND
                && (it_state != LookupIterator::DATA || LookupIterator::IsReadOnly(it))
            {
                let mut result_6 = DirectHandle::<Object>::new();
                let isolate_8 = isolate;
                if !SetPrototypePropertiesSlow(
                    isolate,
                    context,
                    obj,
                    object_boilerplate_description,
                    feedback_cell_array,
                    &raw mut current_slot,
                    index,
                )
                .internal_To_T_const_289_0bbc7(&raw mut result_6)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
                    );
                }
                return result_6.internal_op_deref_const_1a7e3();
            }
            if it_state == LookupIterator::DATA && LookupIterator::HolderIsReceiverOrHiddenPrototype(it) {
                let mut shared = DirectHandle::<SharedFunctionInfo>::new();
                if TryCast_4502(value, &raw mut shared) {
                    // If we were to set an existing property to a SharedFunctionInfo,
                    // there would be the risk of it being returned from IC without being
                    // instantiated.
                    let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
                        TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                            feedback_cell_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_ebc1,
                            current_slot as u32,
                        ),
                        isolate,
                    );
                    {
                        rt::local!(t_1, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(t_1, isolate, shared, context);
                        value = DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>(
                            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_allocation_type(
                                Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                                allocation_type::kYoung,
                            )),
                        );
                    }
                    current_slot = current_slot.wrapping_add(1);
                }
                LookupIterator::UpdateProtector(
                    it,
                    MaybeDirectHandle::<Object>::new(),
                    MaybeDirectHandle::<Object>::new(),
                );
                if Object::SetDataProperty(it, value).v8_IsEmpty_const_ccf13() {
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
                if IsSharedFunctionInfo(value.internal_op_deref_const_1a7e3()) {
                    let accessor_info = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(
                        Factory::lazy_closure_accessor(Isolate::factory(isolate)),
                    );
                    // Unlike SetDataProperty/TransitionAndWriteDataProperty, SetAccessor
                    // doesn't invalidate protectors, so do it here for e.g. `then` or
                    // `next` added to a watched prototype.
                    LookupIterator::UpdateProtector(
                        it,
                        MaybeDirectHandle::<Object>::new(),
                        MaybeDirectHandle::<Object>::new(),
                    );
                    let isolate_9 = isolate;
                    if JSObject::SetAccessor(
                        js_proto,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(key, SourceLocation::CurrentIfDebug()),
                        accessor_info,
                        NONE,
                    )
                    .IsEmpty()
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
                        );
                    }
                } else if Object::TransitionAndWriteDataProperty(
                    it,
                    value,
                    NONE,
                    v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
                    store_origin::kNamed,
                )
                .v8_IsEmpty_const_ccf13()
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
                    );
                }
            }
            result = MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
        }
    }
    result.ToHandleChecked().internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_CreateArrayLiteral(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateArrayLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateArrayLiteral(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = args.at::<HeapObject>(0);
    let literals_index = args.tagged_index_value_at(1);
    let elements = args.at::<ArrayBoilerplateDescription>(2);
    let flags = args.smi_value_at(3);
    let mut result = DirectHandle::<JSObject>::new();
    let isolate_2 = isolate;
    if !CreateLiteral_ArrayLiteralHelper(
        isolate,
        maybe_vector,
        literals_index,
        Handle::<HeapObject>::new_T_172::<ArrayBoilerplateDescription>(elements),
        flags,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_CreateRegExpLiteral(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateRegExpLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateRegExpLiteral(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = args.at::<HeapObject>(0);
    let index = args.tagged_index_value_at(1);
    let pattern = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(2));
    let flags = args.smi_value_at(3);
    if IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        // We don't have a vector; don't create a boilerplate, simply construct a
        // plain JSRegExp instance and return it.
        let mut result = DirectHandle::<JSRegExp>::new();
        let isolate_2 = isolate;
        if !JSRegExp::New(
            isolate,
            pattern,
            Flags::<u32, u32>::base_new_T_8f479(flags as u32),
            JSRegExp::kNoBacktrackLimit,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
    }
    let vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
        maybe_vector,
        SourceLocation::CurrentIfDebug(),
    );
    let literal_slot = FeedbackVector::ToSlot(index as isize);
    let literal_site = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(
            FeedbackVector::Get(vector.internal_op_arrow_const_e867b().op_arrow(), literal_slot),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // This function must not be called when a boilerplate already exists (if it
    // exists, callers should instead copy the boilerplate into a new JSRegExp
    // instance).
    rt::check!(!HasBoilerplate(literal_site), V8_Fatal, c"!HasBoilerplate(literal_site)");
    let mut regexp_instance = DirectHandle::<JSRegExp>::new();
    let isolate_3 = isolate;
    if !JSRegExp::New(isolate, pattern, Flags::<u32, u32>::base_new_T_8f479(flags as u32), JSRegExp::kNoBacktrackLimit)
        .internal_To_T_const_289_0bbc7(&raw mut regexp_instance)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // JSRegExp literal sites are initialized in a two-step process:
    // Uninitialized-Preinitialized, and Preinitialized-Initialized.
    if IsUninitializedLiteralSite(literal_site.internal_op_deref_const_1a7e3()) {
        PreInitializeLiteralSite(DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef(vector), literal_slot);
        return Tagged_Object::new_TaggedImpl_1_usize(regexp_instance.internal_op_deref_const_6bcd5().base.base);
    }
    let data = DirectHandle::<RegExpData>::internal_new_T_Isolate_ptr_439a9(
        JSRegExp::data(
            regexp_instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    let boilerplate =
        FactoryBase::<Factory>::internal_NewRegExpBoilerplateDescription_DirectHandle_RegExpData_Tagged_Smi_735be(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            data,
            Smi::FromInt(
                JSRegExp::flags(regexp_instance.op_arrow().internal_op_arrow_const_e867b().op_arrow()).to_u32() as i32,
            ),
        );
    FeedbackVector::SynchronizedSet(
        vector.internal_op_arrow_const_e867b().op_arrow(),
        literal_slot,
        Tagged_MaybeObject::internal_new_T_674_e6ea9::<RegExpBoilerplateDescription>(
            boilerplate.internal_op_deref_const_6bcd5(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(regexp_instance.internal_op_deref_const_6bcd5().base.base)
}
