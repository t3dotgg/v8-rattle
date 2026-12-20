// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-literals.cc

use crate::instance_types;
use crate::include::v8_maybe::{NULL_MAYBE, just_move, nothing_should_throw};
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast::{AggregateLiteralFlags, ObjectLiteral};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, unimplemented, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::SmallVectorObjectHandleAllocator4;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationType, ArgumentsType, MAX_UINT16, MinimumCapacity, NewJSObjectType, RELEASE_STORE, ShouldThrow,
    StoreOrigin,
};
use crate::src::copies::base::logging::{cmp_lt_impl_i32_u32, cmp_lt_impl_lhs_object};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{
    Isolate, StackLimitCheck, assign_return_failure_on_exception, maybe_return, return_result_or_failure,
    return_result_or_failure_3,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, HandleUninitializedHeapNumber, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::json::json_parser::GetNext;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::allocation_site_scopes::{AllocationSiteContext, AllocationSiteUsageContext};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    cast, try_cast_heap_object_direct_handle, try_cast_heap_object_handle, try_cast_object_direct_handle,
    try_cast_object_handle,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, HAS_DETAILS, NameDictionary,
    NameDictionaryShape, NumberDictionary, NumberDictionaryBaseShape, NumberDictionaryShape,
};
use crate::src::objects::elements_kind::{ElementsKind, is_double_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    CastTraitsArrayBoilerplateDescription, HeapObject, is_array_boilerplate_description,
    is_array_boilerplate_description_heap_object, is_feedback_vector_heap_object, is_internalized_string,
    is_js_array_heap_object, is_js_function, is_js_object, is_name, is_object_boilerplate_description,
    is_object_boilerplate_description_heap_object, is_shared_function_info, is_uninitialized_heap_number,
};
use crate::src::objects::instance_type::is_js_typed_array_map;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_data_object_builder::{HeapNumberMode, JSDataObjectBuilder};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{JSRegExp, JSRegExpFlag, RegExpData};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo, RegExpBoilerplateDescription,
};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsObjectBoilerplateDescription, Object, WriteBarrierMode, is_custom_elements_receiver_map,
};
use crate::src::objects::oddball_predicates::{is_any_hole_heap_object, is_null_object, is_undefined};
use crate::src::objects::property_details::{NONE, PropertyConstness, PropertyDetails, PropertyKind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedSmiUnionAllocationSite, TaggedUnion,
};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionInternalizedString};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{FeedbackSlot, print_f};

pub unsafe fn is_uninitialized_literal_site(literal_site: TaggedObject) -> bool {
    literal_site.base.eq(Smi::zero().base)
}

pub unsafe fn has_boilerplate(literal_site: DirectHandle<Object>) -> bool {
    !is_smi_object(literal_site.deref_object())
}

pub unsafe fn pre_initialize_literal_site(vector: DirectHandle<FeedbackVector>, slot: FeedbackSlot) {
    FeedbackVector::synchronized_set(
        vector.arrow().arrow().arrow(),
        slot,
        TaggedMaybeObject::from_tagged_smi(Smi::from_int(1)),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWalkVisitor<ContextObject> {
    pub site_context: *mut ContextObject,
}

impl<ContextObject: Copy> JSObjectWalkVisitor<ContextObject> {
    #[inline]
    pub unsafe fn new(site_context: *mut ContextObject) -> Self { Self { site_context } }

    #[inline]
    pub unsafe fn site_context(this: *mut Self) -> *mut ContextObject { (*this).site_context }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate {
        AllocationSiteContext::isolate(Self::site_context(this) as *mut AllocationSiteContext)
    }
}

impl JSObjectWalkVisitor<AllocationSiteCreationContext> {
    #[inline]
    pub unsafe fn visit_element_or_property(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        value: Handle<JSObject>,
    ) -> MaybeHandle<JSObject> {
        // Dont create allocation sites for nested object literals
        if !is_js_array_heap_object(value.deref().base) {
            return Self::structure_walk(this, value);
        }
        let current_site = DirectHandle::<AllocationSite>::from_handle(AllocationSiteCreationContext::enter_new_scope(
            Self::site_context(this),
        ));
        let copy_of_value = Self::structure_walk(this, value);
        AllocationSiteCreationContext::exit_scope(
            Self::site_context(this),
            current_site,
            DirectHandle::<JSObject>::from_handle(value),
        );
        copy_of_value
    }

    pub unsafe fn structure_walk(this: *mut Self, object: Handle<JSObject>) -> MaybeHandle<JSObject> {
        let isolate = Self::isolate(this);
        let copying = AllocationSiteCreationContext::COPYING;
        let check = StackLimitCheck::new(isolate);
        if check.has_overflowed() {
            Isolate::stack_overflow(isolate);
            return MaybeHandle::new();
        }
        if Map::is_deprecated(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()) {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::boilerplate_migration_access(isolate)));
            JSObject::migrate_instance(isolate, DirectHandle::<JSObject>::from_handle(object));
        }
        let copy = object;
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !is_js_array_heap_object(copy.deref().base) {
            if JSReceiver::has_fast_properties(copy.arrow().arrow() as *const JSReceiver) {
                let descriptors = DirectHandle::<DescriptorArray>::with_object(
                    Map::instance_descriptors(HeapObject::map(copy.arrow().arrow() as *const HeapObject).arrow()),
                    isolate,
                );
                let mut range =
                    Map::iterate_own_descriptors(HeapObject::map(copy.arrow().arrow() as *const HeapObject).arrow());
                let mut begin = InternalIndexRange::begin(&raw mut range);
                let end = InternalIndexRange::end(&raw mut range);
                while begin.ne(end) {
                    let i = InternalIndex::deref(&raw mut begin);
                    let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), i);
                    let index =
                        FieldIndex::for_details(HeapObject::map(copy.arrow().arrow() as *const HeapObject), details);
                    let raw = JSObject::raw_fast_property_at(copy.arrow().arrow(), index).base;
                    if is_js_object(raw) {
                        let mut value = Handle::<JSObject>::with_object(
                            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                            isolate,
                        );
                        if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                            .to(&raw mut value)
                        {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if copying {
                            JSObject::fast_property_at_put(
                                copy.arrow().arrow(),
                                index,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().is_double() {
                        let mut value: HandleUninitializedHeapNumber = if is_uninitialized_heap_number(raw) {
                            HandleUninitializedHeapNumber::from_handle::<UninitializedHeapNumber>(
                                FactoryBase::<Factory>::new_uninitialized_heap_number(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            )
                        } else {
                            let bits = HeapNumber::value_as_bits(
                                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(raw).arrow(),
                            );
                            HandleUninitializedHeapNumber::from_handle::<HeapNumber>(
                                FactoryBase::<Factory>::new_heap_number_from_bits::<
                                    { AllocationType::Young as u8 },
                                    Isolate,
                                >(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>, bits
                                ),
                            )
                        };
                        JSObject::fast_property_at_put(
                            copy.arrow().arrow(),
                            index,
                            TaggedObject::from_tagged_impl(value.deref_2().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    InternalIndex::inc(&raw mut begin);
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by deep_walk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::migrate_instance.
                let dict = DirectHandle::<NameDictionary>::with_object(
                    JSReceiver::property_dictionary(copy.arrow().arrow() as *const JSReceiver),
                    isolate,
                );
                let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
                    BaseShape<DirectHandle<Name>>,
                >(isolate, dict);
                let key_indices_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    key_indices.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                for i in 0..key_indices_len {
                    let key_index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                        key_indices.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    )) as usize);
                    let raw = Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dict.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        key_index,
                    );
                    if !is_js_object(raw) {
                        continue;
                    }
                    let mut value = Handle::<JSObject>::with_object(
                        cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                        isolate,
                    );
                    if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                        .to(&raw mut value)
                    {
                        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    if copying {
                        Dictionary::<NameDictionary, NameDictionaryShape>::value_at_put::<
                            { NameDictionary::ENTRY_VALUE_INDEX },
                        >(
                            dict.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            key_index,
                            TaggedObject::from_tagged_impl(value.deref().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                JSObject::elements(copy.arrow().arrow()).arrow(),
            )) == 0
            {
                return MaybeHandle::from_handle::<JSObject>(copy);
            }
        }
        // Deep copy own elements.
        match JSObject::get_elements_kind(copy.arrow().arrow()) {
            ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                let elements = DirectHandle::<FixedArray>::with_object(
                    cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                        copy.arrow().arrow(),
                    )),
                    isolate,
                );
                let elements_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    elements.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                if !HeapObject::map(elements.arrow().arrow().arrow() as *const HeapObject)
                    .base
                    .base
                    .eq(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map().base.base.base)
                {
                    for i in 0..elements_len {
                        let raw = <TaggedArrayBase<FixedArray, Object>>::get(
                            elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        );
                        if !is_js_object(raw) {
                            continue;
                        }
                        let mut value = Handle::<JSObject>::with_object(
                            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                            isolate,
                        );
                        if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                            .to(&raw mut value)
                        {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if copying {
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                                i,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                DEFAULT_MODE,
                            );
                        }
                    }
                }
            }
            ElementsKind::DICTIONARY_ELEMENTS => {
                let element_dictionary = DirectHandle::<NumberDictionary>::with_object(
                    JSObject::element_dictionary(copy.arrow().arrow()),
                    isolate,
                );
                let mut range =
                    HashTableBase::iterate_entries(element_dictionary.arrow().arrow().arrow() as *const HashTableBase);
                let mut begin = InternalIndexRange::begin(&raw mut range);
                let end = InternalIndexRange::end(&raw mut range);
                while begin.ne(end) {
                    'next: {
                        let i = InternalIndex::deref(&raw mut begin);
                        let raw = Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at::<
                            { NumberDictionary::ENTRY_VALUE_INDEX },
                        >(
                            element_dictionary.arrow().arrow().arrow()
                                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            i,
                        );
                        if !is_js_object(raw) {
                            break 'next;
                        }
                        let mut value = Handle::<JSObject>::with_object(
                            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                            isolate,
                        );
                        if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                            .to(&raw mut value)
                        {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if copying {
                            Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at_put::<
                                { NumberDictionary::ENTRY_VALUE_INDEX },
                            >(
                                element_dictionary.arrow().arrow().arrow()
                                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                                i,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        }
                    }
                    InternalIndex::inc(&raw mut begin);
                }
            }
            ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                unimplemented!();
            }
            ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
            | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
            | ElementsKind::WASM_ARRAY_ELEMENTS => {
                unreachable!();
            }
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::UINT32_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::BIGUINT64_ELEMENTS
            | ElementsKind::BIGINT64_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS
            | ElementsKind::FLOAT32_ELEMENTS
            | ElementsKind::FLOAT64_ELEMENTS
            | ElementsKind::FLOAT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
            | ElementsKind::RAB_GSAB_INT8_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
            | ElementsKind::RAB_GSAB_INT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
            | ElementsKind::RAB_GSAB_INT32_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                // Typed elements cannot be created using an object literal.
                unreachable!();
            }
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::PACKED_DOUBLE_ELEMENTS
            | ElementsKind::HOLEY_DOUBLE_ELEMENTS
            | ElementsKind::NO_ELEMENTS => {
                // No contained objects, nothing to do.
            }
        }
        MaybeHandle::from_handle::<JSObject>(copy)
    }
}

impl JSObjectWalkVisitor<AllocationSiteUsageContext> {
    #[inline]
    pub unsafe fn visit_element_or_property(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        value: Handle<JSObject>,
    ) -> MaybeHandle<JSObject> {
        // Dont create allocation sites for nested object literals
        if !is_js_array_heap_object(value.deref().base) {
            return Self::structure_walk(this, value);
        }
        DirectHandle::<AllocationSite>::from_handle(AllocationSiteUsageContext::enter_new_scope(Self::site_context(
            this,
        )));
        let copy_of_value = Self::structure_walk(this, value);
        copy_of_value
    }

    pub unsafe fn structure_walk(this: *mut Self, object: Handle<JSObject>) -> MaybeHandle<JSObject> {
        let isolate = Self::isolate(this);
        let copying = AllocationSiteUsageContext::COPYING;
        let check = StackLimitCheck::new(isolate);
        if check.has_overflowed() {
            Isolate::stack_overflow(isolate);
            return MaybeHandle::new();
        }
        if Map::is_deprecated(HeapObject::map(object.arrow().arrow() as *const HeapObject).arrow()) {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::boilerplate_migration_access(isolate)));
            JSObject::migrate_instance(isolate, DirectHandle::<JSObject>::from_handle(object));
        }
        // JSFunction objects are not allowed to be in normal boilerplates at all.
        let mut site_to_pass = DirectHandle::<AllocationSite>::new();
        if AllocationSiteUsageContext::should_track_allocation_site(
            Self::site_context(this),
            DirectHandle::<JSObject>::from_handle(object),
        ) {
            site_to_pass = AllocationSiteContext::current(Self::site_context(this) as *mut AllocationSiteContext);
        }
        let copy = Factory::copy_js_object_with_allocation_site(
            Isolate::factory(isolate),
            DirectHandle::<JSObject>::from_handle(object),
            site_to_pass,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !is_js_array_heap_object(copy.deref().base) {
            if JSReceiver::has_fast_properties(copy.arrow().arrow() as *const JSReceiver) {
                let descriptors = DirectHandle::<DescriptorArray>::with_object(
                    Map::instance_descriptors(HeapObject::map(copy.arrow().arrow() as *const HeapObject).arrow()),
                    isolate,
                );
                let mut range =
                    Map::iterate_own_descriptors(HeapObject::map(copy.arrow().arrow() as *const HeapObject).arrow());
                let mut begin = InternalIndexRange::begin(&raw mut range);
                let end = InternalIndexRange::end(&raw mut range);
                while begin.ne(end) {
                    let i = InternalIndex::deref(&raw mut begin);
                    let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), i);
                    let index =
                        FieldIndex::for_details(HeapObject::map(copy.arrow().arrow() as *const HeapObject), details);
                    let raw = JSObject::raw_fast_property_at(copy.arrow().arrow(), index).base;
                    if is_js_object(raw) {
                        let mut value = Handle::<JSObject>::with_object(
                            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                            isolate,
                        );
                        if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                            .to(&raw mut value)
                        {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if copying {
                            JSObject::fast_property_at_put(
                                copy.arrow().arrow(),
                                index,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().is_double() {
                        let mut value: HandleUninitializedHeapNumber = if is_uninitialized_heap_number(raw) {
                            HandleUninitializedHeapNumber::from_handle::<UninitializedHeapNumber>(
                                FactoryBase::<Factory>::new_uninitialized_heap_number(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            )
                        } else {
                            let bits = HeapNumber::value_as_bits(
                                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(raw).arrow(),
                            );
                            HandleUninitializedHeapNumber::from_handle::<HeapNumber>(
                                FactoryBase::<Factory>::new_heap_number_from_bits::<
                                    { AllocationType::Young as u8 },
                                    Isolate,
                                >(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>, bits
                                ),
                            )
                        };
                        JSObject::fast_property_at_put(
                            copy.arrow().arrow(),
                            index,
                            TaggedObject::from_tagged_impl(value.deref_2().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    InternalIndex::inc(&raw mut begin);
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by deep_walk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::migrate_instance.
                let dict = DirectHandle::<NameDictionary>::with_object(
                    JSReceiver::property_dictionary(copy.arrow().arrow() as *const JSReceiver),
                    isolate,
                );
                let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
                    BaseShape<DirectHandle<Name>>,
                >(isolate, dict);
                let key_indices_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    key_indices.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                for i in 0..key_indices_len {
                    let key_index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                        key_indices.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    )) as usize);
                    let raw = Dictionary::<NameDictionary, NameDictionaryShape>::value_at::<
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dict.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        key_index,
                    );
                    if !is_js_object(raw) {
                        continue;
                    }
                    let mut value = Handle::<JSObject>::with_object(
                        cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                        isolate,
                    );
                    if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                        .to(&raw mut value)
                    {
                        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    if copying {
                        Dictionary::<NameDictionary, NameDictionaryShape>::value_at_put::<
                            { NameDictionary::ENTRY_VALUE_INDEX },
                        >(
                            dict.arrow().arrow().arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            key_index,
                            TaggedObject::from_tagged_impl(value.deref().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                JSObject::elements(copy.arrow().arrow()).arrow(),
            )) == 0
            {
                return MaybeHandle::from_handle::<JSObject>(copy);
            }
        }
        // Deep copy own elements.
        match JSObject::get_elements_kind(copy.arrow().arrow()) {
            ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                let elements = DirectHandle::<FixedArray>::with_object(
                    cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                        copy.arrow().arrow(),
                    )),
                    isolate,
                );
                let elements_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    elements.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                if !HeapObject::map(elements.arrow().arrow().arrow() as *const HeapObject)
                    .base
                    .base
                    .eq(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map().base.base.base)
                {
                    for i in 0..elements_len {
                        let raw = <TaggedArrayBase<FixedArray, Object>>::get(
                            elements.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        );
                        if !is_js_object(raw) {
                            continue;
                        }
                        let mut value = Handle::<JSObject>::with_object(
                            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                            isolate,
                        );
                        if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                            .to(&raw mut value)
                        {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if copying {
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                                i,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                DEFAULT_MODE,
                            );
                        }
                    }
                }
            }
            ElementsKind::DICTIONARY_ELEMENTS => {
                let element_dictionary = DirectHandle::<NumberDictionary>::with_object(
                    JSObject::element_dictionary(copy.arrow().arrow()),
                    isolate,
                );
                let mut range =
                    HashTableBase::iterate_entries(element_dictionary.arrow().arrow().arrow() as *const HashTableBase);
                let mut begin = InternalIndexRange::begin(&raw mut range);
                let end = InternalIndexRange::end(&raw mut range);
                while begin.ne(end) {
                    'next: {
                        let i = InternalIndex::deref(&raw mut begin);
                        let raw = Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at::<
                            { NumberDictionary::ENTRY_VALUE_INDEX },
                        >(
                            element_dictionary.arrow().arrow().arrow()
                                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                            i,
                        );
                        if !is_js_object(raw) {
                            break 'next;
                        }
                        let mut value = Handle::<JSObject>::with_object(
                            cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(raw),
                            isolate,
                        );
                        if !Self::visit_element_or_property(this, DirectHandle::<JSObject>::from_handle(copy), value)
                            .to(&raw mut value)
                        {
                            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if copying {
                            Dictionary::<NumberDictionary, NumberDictionaryShape>::value_at_put::<
                                { NumberDictionary::ENTRY_VALUE_INDEX },
                            >(
                                element_dictionary.arrow().arrow().arrow()
                                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                                i,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        }
                    }
                    InternalIndex::inc(&raw mut begin);
                }
            }
            ElementsKind::FAST_SLOPPY_ARGUMENTS_ELEMENTS | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS => {
                unimplemented!();
            }
            ElementsKind::FAST_STRING_WRAPPER_ELEMENTS
            | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
            | ElementsKind::WASM_ARRAY_ELEMENTS => {
                unreachable!();
            }
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::UINT32_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::BIGUINT64_ELEMENTS
            | ElementsKind::BIGINT64_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS
            | ElementsKind::FLOAT32_ELEMENTS
            | ElementsKind::FLOAT64_ELEMENTS
            | ElementsKind::FLOAT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_ELEMENTS
            | ElementsKind::RAB_GSAB_INT8_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT16_ELEMENTS
            | ElementsKind::RAB_GSAB_INT16_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT32_ELEMENTS
            | ElementsKind::RAB_GSAB_INT32_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS
            | ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS
            | ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => {
                // Typed elements cannot be created using an object literal.
                unreachable!();
            }
            ElementsKind::PACKED_SMI_ELEMENTS
            | ElementsKind::HOLEY_SMI_ELEMENTS
            | ElementsKind::PACKED_DOUBLE_ELEMENTS
            | ElementsKind::HOLEY_DOUBLE_ELEMENTS
            | ElementsKind::NO_ELEMENTS => {
                // No contained objects, nothing to do.
            }
        }
        MaybeHandle::from_handle::<JSObject>(copy)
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
    pub unsafe fn enter_new_scope(this: *mut Self) -> Handle<AllocationSite> {
        let scope_site: Handle<AllocationSite>;
        if AllocationSiteContext::top(this as *mut AllocationSiteContext).is_null() {
            // We are creating the top level AllocationSite as opposed to a nested
            // AllocationSite.
            AllocationSiteContext::initialize_traversal(
                this as *mut AllocationSiteContext,
                Factory::new_allocation_site(Isolate::factory(AllocationSiteContext::isolate(
                    this as *mut AllocationSiteContext,
                ))),
            );
            scope_site = Handle::<AllocationSite>::with_object(
                AllocationSiteContext::top(this as *mut AllocationSiteContext).deref(),
                AllocationSiteContext::isolate(this as *mut AllocationSiteContext),
            );
            if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_bool() {
                print_f(
                    c"*** Creating top level AllocationSite %p\n".as_ptr(),
                    rt::va!(HeapObject::ptr(scope_site.arrow().arrow() as *const HeapObject) as *mut rt::c_void),
                );
            }
        } else {
            scope_site = Factory::new_allocation_site(Isolate::factory(AllocationSiteContext::isolate(
                this as *mut AllocationSiteContext,
            )));
            if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_bool() {
                print_f(
                    c"*** Creating nested AllocationSite (top, current, new) (%p, %p, %p)\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(
                            AllocationSiteContext::top(this as *mut AllocationSiteContext).arrow().arrow().arrow()
                                as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(
                            AllocationSiteContext::current(this as *mut AllocationSiteContext).arrow().arrow().arrow()
                                as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(scope_site.arrow().arrow() as *const HeapObject) as *mut rt::c_void
                    ),
                );
            }
            AllocationSite::set_nested_site(
                AllocationSiteContext::current(this as *mut AllocationSiteContext).arrow().arrow().arrow(),
                TaggedSmiUnionAllocationSite::from_tagged::<AllocationSite>(scope_site.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            AllocationSiteContext::update_current_site(this as *mut AllocationSiteContext, scope_site.deref());
        }
        scope_site
    }

    #[inline]
    pub unsafe fn exit_scope(
        this: *mut Self,
        scope_site: DirectHandle<AllocationSite>,
        object: DirectHandle<JSObject>,
    ) {
        if object.is_null() {
            return;
        }
        AllocationSite::set_boilerplate(
            scope_site.arrow().arrow().arrow(),
            object.deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_bool() {
            let top_level = !scope_site.is_null()
                && AllocationSiteContext::top(this as *mut AllocationSiteContext)
                    .is_identical_to_direct_handle::<AllocationSite>(scope_site);
            if top_level {
                print_f(
                    c"*** Setting AllocationSite %p transition_info %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(scope_site.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                        HeapObject::ptr(object.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void
                    ),
                );
            } else {
                print_f(
                    c"*** Setting AllocationSite (%p, %p) transition_info %p\n".as_ptr(),
                    rt::va!(
                        HeapObject::ptr(
                            AllocationSiteContext::top(this as *mut AllocationSiteContext).arrow().arrow().arrow()
                                as *const HeapObject
                        ) as *mut rt::c_void,
                        HeapObject::ptr(scope_site.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void,
                        HeapObject::ptr(object.arrow().arrow().arrow() as *const HeapObject) as *mut rt::c_void
                    ),
                );
            }
        }
    }

    pub const COPYING: bool = false;
}

pub unsafe fn deep_walk(
    object: Handle<JSObject>,
    site_context: *mut AllocationSiteCreationContext,
) -> MaybeDirectHandle<JSObject> {
    let mut v = JSObjectWalkVisitor::<AllocationSiteCreationContext>::new(site_context);
    let result = MaybeDirectHandle::<JSObject>::from_maybe_handle(
        JSObjectWalkVisitor::<AllocationSiteCreationContext>::structure_walk(&raw mut v, object),
    );
    result
}

pub unsafe fn deep_copy(
    object: Handle<JSObject>,
    site_context: *mut AllocationSiteUsageContext,
) -> MaybeDirectHandle<JSObject> {
    let mut v = JSObjectWalkVisitor::<AllocationSiteUsageContext>::new(site_context);
    let copy = MaybeDirectHandle::<JSObject>::from_maybe_handle(
        JSObjectWalkVisitor::<AllocationSiteUsageContext>::structure_walk(&raw mut v, object),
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
    pub unsafe fn create(
        isolate: *mut Isolate,
        description: Handle<HeapObject>,
        flags: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject> {
        let object_boilerplate_description =
            cast::<Handle<HeapObject>, Handle<ObjectBoilerplateDescription>, ObjectBoilerplateDescription, HeapObject>(
                description,
            );
        create_object_literal(
            isolate,
            DirectHandle::<ObjectBoilerplateDescription>::from_handle(object_boilerplate_description),
            flags,
            allocation,
        )
    }
}

pub trait Create: Sized {
    unsafe fn create(
        isolate: *mut Isolate,
        description: Handle<HeapObject>,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject>;
}

impl Create for ObjectLiteralHelper {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        description: Handle<HeapObject>,
        flags: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject> {
        ObjectLiteralHelper::create(isolate, description, flags, allocation)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteralHelper {
    pub _empty: u8,
}

impl ArrayLiteralHelper {
    #[inline]
    pub unsafe fn create(
        isolate: *mut Isolate,
        description: Handle<HeapObject>,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject> {
        let array_boilerplate_description =
            cast::<Handle<HeapObject>, Handle<ArrayBoilerplateDescription>, ArrayBoilerplateDescription, HeapObject>(
                description,
            );
        create_array_literal(
            isolate,
            DirectHandle::<ArrayBoilerplateDescription>::from_handle(array_boilerplate_description),
            allocation,
        )
    }
}

impl Create for ArrayLiteralHelper {
    #[inline(always)]
    unsafe fn create(
        isolate: *mut Isolate,
        description: Handle<HeapObject>,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle<JSObject> {
        ArrayLiteralHelper::create(isolate, description, flags_not_used, allocation)
    }
}

pub unsafe fn create_object_literal_with_null_proto(
    isolate: *mut Isolate,
    object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    flags: i32,
    allocation: AllocationType,
) -> Handle<JSObject> {
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let use_fast_elements = (flags & ObjectLiteral::FAST_ELEMENTS as i32) != 0;
    let number_of_properties =
        ObjectBoilerplateDescription::backing_store_size(object_boilerplate_description.arrow().arrow().arrow());
    // Ignoring number_of_properties for force dictionary map with
    // __proto__:null.
    let map = direct_handle_tagged::<Tagged<Map>, Map>(
        Context::slow_object_with_null_prototype_map(native_context.arrow().arrow().arrow() as *const Context),
        isolate,
    );
    let boilerplate = Factory::new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
        Isolate::factory(isolate),
        map,
        number_of_properties,
        allocation,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    // Normalize the elements of the boilerplate to save space if needed.
    if !use_fast_elements {
        JSObject::normalize_elements(isolate, DirectHandle::<JSObject>::from_handle(boilerplate));
    }
    // TODO(leszeks): This path could be faster, e.g. we could populate the
    // property dictionary directly.
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.arrow().arrow().arrow(),
    );
    for index in 0..length {
        let key = DirectHandle::<UnionInternalizedString>::with_object_tagged_2(
            ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow().arrow(), index),
            isolate,
        );
        let mut value = DirectHandle::<Object>::with_object_object(
            ObjectBoilerplateDescription::value(object_boilerplate_description.arrow().arrow().arrow(), index),
            isolate,
        );
        let mut ho_value = DirectHandle::<HeapObject>::new();
        if try_cast_object_direct_handle::<HeapObject, (), (), (), ()>(value, &raw mut ho_value) {
            let mut array_desc = DirectHandle::<ArrayBoilerplateDescription>::new();
            if try_cast_heap_object_direct_handle::<ArrayBoilerplateDescription, CastTraitsArrayBoilerplateDescription>(
                ho_value,
                &raw mut array_desc,
            ) {
                value = DirectHandle::<Object>::from_handle_js_object(create_array_literal(
                    isolate, array_desc, allocation,
                ));
            } else {
                let mut obj_desc = DirectHandle::<ObjectBoilerplateDescription>::new();
                if try_cast_heap_object_direct_handle::<
                    ObjectBoilerplateDescription,
                    CastTraitsObjectBoilerplateDescription,
                >(ho_value, &raw mut obj_desc)
                {
                    value = DirectHandle::<Object>::from_handle_js_object(create_object_literal(
                        isolate,
                        obj_desc,
                        ObjectBoilerplateDescription::flags(obj_desc.arrow().arrow().arrow()),
                        allocation,
                    ));
                }
            }
        }
        let mut element_index: u32 = 0;
        if Object::to_array_index(key.deref_3().base, &raw mut element_index) {
            // Array index (uint32).
            JSObject::set_own_element_ignore_attributes(
                DirectHandle::<JSObject>::from_handle(boilerplate),
                element_index as usize,
                value,
                NONE,
            )
            .check();
        } else {
            let name = DirectHandle::<String>::from_direct_handle_internalized_string(cast::<
                DirectHandle<UnionInternalizedString>,
                DirectHandle<InternalizedString>,
                InternalizedString,
                UnionInternalizedString,
            >(key));
            JSObject::set_own_property_ignore_attributes(
                DirectHandle::<JSObject>::from_handle(boilerplate),
                DirectHandle::<Name>::from_direct_handle(name),
                value,
                NONE,
            )
            .check();
        }
    }
    boilerplate
}

/// Helper class for iterating an ObjectBoilerplateDescription for use with
/// JSDataObjectBuilder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionIterator {
    pub object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    pub isolate: *mut Isolate,
    pub allocation: AllocationType,
    pub i: i32,
    pub start: i32,
    pub length: i32,
    pub materialized_values: SmallVectorObjectHandleAllocator4,
}

impl ObjectBoilerplateDescriptionIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SmallVectorObjectHandleAllocator4::destroy(&raw mut (*this).materialized_values);
    }
}

/// Helper class for revisiting values already iterated by this iterator, in
/// particular avoiding re-materialising nested values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RevisitValueIterator {
    pub object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    pub materialized_values_it: *mut Handle<Object>,
    pub materialized_values_end: *mut Handle<Object>,
    pub isolate: *mut Isolate,
    pub i: i32,
    pub length: i32,
}

impl RevisitValueIterator {
    #[inline]
    pub unsafe fn get_next(this: *mut Self) -> TaggedObject {
        let mut value = ObjectBoilerplateDescription::value(
            (*this).object_boilerplate_description.arrow().arrow().arrow(),
            (*this).i,
        );
        // Potentially re-use an already materialized value.
        if is_array_boilerplate_description(value) || is_object_boilerplate_description(value) {
            let _cmp = cmp_lt_impl_lhs_object((*this).materialized_values_it, (*this).materialized_values_end);
            rt::check!(_cmp, v8_fatal, c"materialized_values_it < materialized_values_end");
            let v = (*this).materialized_values_it;
            (*this).materialized_values_it = v.add(1);
            value = (*v).deref_object();
        }
        // Advance to the next string name.
        (*this).i = (*this).i.wrapping_add(1);
        while (*this).i < (*this).length {
            if is_internalized_string(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description.arrow().arrow().arrow(),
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
    pub const MAY_HAVE_DUPLICATE_KEYS: bool = false;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
        isolate: *mut Isolate,
        allocation: AllocationType,
    ) {
        (*this).object_boilerplate_description = object_boilerplate_description;
        (*this).isolate = isolate;
        (*this).allocation = allocation;
        (*this).i = 0;
        (*this).start = 0;
        (*this).length = ObjectBoilerplateDescription::boilerplate_properties_count(
            (*this).object_boilerplate_description.arrow().arrow().arrow(),
        );
        (*this).materialized_values = rt::zeroed!(SmallVectorObjectHandleAllocator4);
        SmallVectorObjectHandleAllocator4::construct_5(&raw mut (*this).materialized_values);
        while (*this).i < (*this).length {
            if is_internalized_string(
                ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow().arrow(), (*this).i)
                    .base,
            ) {
                break;
            }
            (*this).i = (*this).i.wrapping_add(1);
        }
        (*this).start = (*this).i;
    }

    #[inline]
    pub unsafe fn get_key(this: *mut Self) -> Handle<InternalizedString> {
        handle::<Tagged<InternalizedString>, InternalizedString>(
            cast::<
                TaggedUnion<UnionInternalizedString, TaggedObject>,
                Tagged<InternalizedString>,
                InternalizedString,
                UnionInternalizedString,
            >(ObjectBoilerplateDescription::name(
                (*this).object_boilerplate_description.arrow().arrow().arrow(),
                (*this).i,
            )),
            (*this).isolate,
        )
    }

    #[inline]
    pub unsafe fn get_value(this: *mut Self, will_revisit: bool) -> Handle<Object> {
        let mut value = Handle::<Object>::with_object_object(
            ObjectBoilerplateDescription::value(
                (*this).object_boilerplate_description.arrow().arrow().arrow(),
                (*this).i,
            ),
            (*this).isolate,
        );
        let mut ho_value = Handle::<HeapObject>::new();
        if try_cast_object_handle::<HeapObject>(value, &raw mut ho_value) {
            let mut array_desc = Handle::<ArrayBoilerplateDescription>::new();
            if try_cast_heap_object_handle::<ArrayBoilerplateDescription, CastTraitsArrayBoilerplateDescription>(
                ho_value,
                &raw mut array_desc,
            ) {
                value = Handle::<Object>::from_handle::<JSObject>(create_array_literal(
                    (*this).isolate,
                    DirectHandle::<ArrayBoilerplateDescription>::from_handle(array_desc),
                    (*this).allocation,
                ));
                if will_revisit {
                    SmallVectorObjectHandleAllocator4::push_back(&raw mut (*this).materialized_values, value);
                }
            } else {
                let mut obj_desc = Handle::<ObjectBoilerplateDescription>::new();
                if try_cast_heap_object_handle::<ObjectBoilerplateDescription, CastTraitsObjectBoilerplateDescription>(
                    ho_value,
                    &raw mut obj_desc,
                ) {
                    value = Handle::<Object>::from_handle::<JSObject>(create_object_literal(
                        (*this).isolate,
                        DirectHandle::<ObjectBoilerplateDescription>::from_handle(obj_desc),
                        ObjectBoilerplateDescription::flags(obj_desc.arrow().arrow()),
                        (*this).allocation,
                    ));
                    if will_revisit {
                        SmallVectorObjectHandleAllocator4::push_back(&raw mut (*this).materialized_values, value);
                    }
                }
            }
        }
        value
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        if (*this).i >= (*this).length {
            return;
        }
        (*this).i = (*this).i.wrapping_add(1);
        while (*this).i < (*this).length {
            if is_internalized_string(
                ObjectBoilerplateDescription::name(
                    (*this).object_boilerplate_description.arrow().arrow().arrow(),
                    (*this).i,
                )
                .base,
            ) {
                break;
            }
            (*this).i = (*this).i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn done(this: *mut Self) -> bool { (*this).i >= (*this).length }

    #[inline]
    pub unsafe fn revisit_values(this: *mut Self) -> RevisitValueIterator {
        let mut v = rt::room!(RevisitValueIterator);
        v.object_boilerplate_description = (*this).object_boilerplate_description;
        v.materialized_values_it = SmallVectorObjectHandleAllocator4::begin(&raw mut (*this).materialized_values);
        v.materialized_values_end = SmallVectorObjectHandleAllocator4::end(&raw mut (*this).materialized_values);
        v.isolate = (*this).isolate;
        v.i = (*this).start;
        v.length = ObjectBoilerplateDescription::boilerplate_properties_count(
            v.object_boilerplate_description.arrow().arrow().arrow(),
        );
        v
    }
}

impl rt::Destroy for ObjectBoilerplateDescriptionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectBoilerplateDescriptionIterator) {
        ObjectBoilerplateDescriptionIterator::destroy(this)
    }
}

impl GetNext for RevisitValueIterator {
    #[inline(always)]
    unsafe fn get_next(this: *mut Self) -> TaggedObject { RevisitValueIterator::get_next(this) }
}

pub unsafe fn create_object_literal(
    isolate: *mut Isolate,
    object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    flags: i32,
    allocation: AllocationType,
) -> Handle<JSObject> {
    DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    let has_null_prototype = (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0;
    if has_null_prototype {
        return create_object_literal_with_null_proto(isolate, object_boilerplate_description, flags, allocation);
    }
    // Fast path using manual elements initialisation and JSDataObjectBuilder.

    let use_fast_elements = (flags & ObjectLiteral::FAST_ELEMENTS as i32) != 0;
    let number_of_properties =
        ObjectBoilerplateDescription::backing_store_size(object_boilerplate_description.arrow().arrow().arrow());
    let length = ObjectBoilerplateDescription::boilerplate_properties_count(
        object_boilerplate_description.arrow().arrow().arrow(),
    );
    // First iterate to count the elements and find the max element index.
    // TODO(leszeks): We could already at parse-time figure out if there are any
    // elements and avoid this step.
    let mut element_count: i32 = 0;
    let mut max_element_index: u32 = 0;
    for i in 0..length {
        let mut element_index: u32 = 0;
        if Object::to_array_index(
            ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow().arrow(), i).base,
            &raw mut element_index,
        ) {
            element_count = element_count.wrapping_add(1);
            if element_index > max_element_index {
                max_element_index = element_index;
            }
        }
    }
    // Then allocate the appropriate element container.
    let mut elements_kind = ElementsKind::PACKED_SMI_ELEMENTS;
    let elements: DirectHandle<FixedArray> = if use_fast_elements {
        elements_kind = ElementsKind::HOLEY_ELEMENTS;
        if element_count > 0 {
            DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                max_element_index.wrapping_add(1),
                AllocationType::Young,
            ))
        } else {
            DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ))
        }
    } else {
        elements_kind = ElementsKind::DICTIONARY_ELEMENTS;
        DirectHandle::<FixedArray>::from_handle_number_dictionary(
            HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                isolate,
                element_count as u32,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ),
        )
    };
    // Fill the element container with values.
    for i in 0..length {
        let mut element_index: u32 = 0;
        if !Object::to_array_index(
            ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow().arrow(), i).base,
            &raw mut element_index,
        ) {
            continue;
        }
        let mut value = direct_handle_tagged::<TaggedObject, Object>(
            ObjectBoilerplateDescription::value(object_boilerplate_description.arrow().arrow().arrow(), i),
            isolate,
        );
        let mut ho_value = DirectHandle::<HeapObject>::new();
        if try_cast_object_direct_handle::<HeapObject, (), (), (), ()>(value, &raw mut ho_value) {
            let mut array_desc = DirectHandle::<ArrayBoilerplateDescription>::new();
            if try_cast_heap_object_direct_handle::<ArrayBoilerplateDescription, CastTraitsArrayBoilerplateDescription>(
                ho_value,
                &raw mut array_desc,
            ) {
                value = DirectHandle::<Object>::from_handle_js_object(create_array_literal(
                    isolate, array_desc, allocation,
                ));
            } else {
                let mut obj_desc = DirectHandle::<ObjectBoilerplateDescription>::new();
                if try_cast_heap_object_direct_handle::<
                    ObjectBoilerplateDescription,
                    CastTraitsObjectBoilerplateDescription,
                >(ho_value, &raw mut obj_desc)
                {
                    value = DirectHandle::<Object>::from_handle_js_object(create_object_literal(
                        isolate,
                        obj_desc,
                        ObjectBoilerplateDescription::flags(obj_desc.arrow().arrow().arrow()),
                        allocation,
                    ));
                }
            }
        }
        if use_fast_elements {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                elements.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                element_index,
                value.deref_object(),
                DEFAULT_MODE,
            );
        } else {
            let dict = cast::<DirectHandle<FixedArray>, DirectHandle<NumberDictionary>, NumberDictionary, FixedArray>(
                elements,
            );
            let details =
                PropertyDetails::with_kind_and_constness(PropertyKind::Data, NONE, PropertyConstness::Const, 0);
            Dictionary::<NumberDictionary, NumberDictionaryShape>::unchecked_add::<
                u32,
                NumberDictionaryBaseShape,
                { NumberDictionary::ENTRY_VALUE_INDEX },
                { HAS_DETAILS },
                BaseDictionaryShape<u32>,
                NumberDictionaryShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
                { NumberDictionary::ENTRY_DETAILS_INDEX },
            >(isolate, dict, element_index, value, details);
        }
    }
    if !use_fast_elements {
        let dict =
            cast::<DirectHandle<FixedArray>, DirectHandle<NumberDictionary>, NumberDictionary, FixedArray>(elements);
        HashTableBase::set_initial_number_of_elements(
            dict.arrow().arrow().arrow() as *mut HashTableBase,
            element_count,
        );
        NumberDictionary::update_max_number_key(
            dict.arrow().arrow().arrow(),
            max_element_index,
            DirectHandle::<JSObject>::from_handle(Handle::<JSObject>::null()),
        );
    }
    // Finally, use JSDataObjectBuilder to build the object itself.
    rt::local!(
        builder = JSDataObjectBuilder::construct(
            isolate,
            elements_kind,
            number_of_properties,
            DirectHandle::<Map>::new(),
            HeapNumberMode::NormalHeapNumbers
        )
    );
    {
        rt::temp!(t, ObjectBoilerplateDescriptionIterator);
        ObjectBoilerplateDescriptionIterator::construct(t.p(), object_boilerplate_description, isolate, allocation);
        JSDataObjectBuilder::build_from_iterator_object_boilerplate_description_iterator(
            builder,
            t.live(),
            MaybeDirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(elements),
        )
    }
}

pub unsafe fn create_array_literal(
    isolate: *mut Isolate,
    array_boilerplate_description: DirectHandle<ArrayBoilerplateDescription>,
    allocation: AllocationType,
) -> Handle<JSObject> {
    let constant_elements_kind =
        ArrayBoilerplateDescription::elements_kind(array_boilerplate_description.arrow().arrow().arrow());
    let constant_elements_values = Handle::<FixedArrayBase>::with_object(
        ArrayBoilerplateDescription::constant_elements(array_boilerplate_description.arrow().arrow().arrow()),
        isolate,
    );
    // Create the JSArray.
    let copied_elements_values: Handle<FixedArrayBase>;
    if is_double_elements_kind(constant_elements_kind) {
        copied_elements_values =
            Handle::<FixedArrayBase>::from_handle::<FixedDoubleArray>(Factory::copy_fixed_double_array(
                Isolate::factory(isolate),
                cast::<Handle<FixedArrayBase>, Handle<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    constant_elements_values,
                ),
            ));
    } else {
        let is_cow = HeapObject::map(constant_elements_values.arrow().arrow() as *const HeapObject)
            .base
            .base
            .eq(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map().base.base.base);
        if is_cow {
            copied_elements_values = constant_elements_values;
        } else {
            let fixed_array_values = cast::<Handle<FixedArrayBase>, Handle<FixedArray>, FixedArray, FixedArrayBase>(
                constant_elements_values,
            );
            let fixed_array_values_copy = Factory::copy_fixed_array(Isolate::factory(isolate), fixed_array_values);
            copied_elements_values = Handle::<FixedArrayBase>::from_handle::<FixedArray>(fixed_array_values_copy);
            let fixed_array_values_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                fixed_array_values.arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..fixed_array_values_len {
                let value = <TaggedArrayBase<FixedArray, Object>>::get(
                    fixed_array_values_copy.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                let mut value_heap_object = TaggedHeapObject::new();
                if !value.base.get_heap_object_with_isolate_and_result(isolate, &raw mut value_heap_object) {
                    continue;
                }
                if is_any_hole_heap_object(value_heap_object) {
                    continue;
                }
                if is_array_boilerplate_description_heap_object(value_heap_object) {
                    let _sub_scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate = DirectHandle::<ArrayBoilerplateDescription>::with_object(
                        cast::<
                            TaggedHeapObject,
                            Tagged<ArrayBoilerplateDescription>,
                            ArrayBoilerplateDescription,
                            HeapObject,
                        >(value_heap_object),
                        isolate,
                    );
                    let result =
                        DirectHandle::<JSObject>::from_handle(create_array_literal(isolate, boilerplate, allocation));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        fixed_array_values_copy.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(result.deref().base.base),
                        DEFAULT_MODE,
                    );
                } else if is_object_boilerplate_description_heap_object(value_heap_object) {
                    let _sub_scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate = DirectHandle::<ObjectBoilerplateDescription>::with_object(
                        cast::<
                            TaggedHeapObject,
                            Tagged<ObjectBoilerplateDescription>,
                            ObjectBoilerplateDescription,
                            HeapObject,
                        >(value_heap_object),
                        isolate,
                    );
                    let result = DirectHandle::<JSObject>::from_handle(create_object_literal(
                        isolate,
                        boilerplate,
                        ObjectBoilerplateDescription::flags(boilerplate.arrow().arrow().arrow()),
                        allocation,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        fixed_array_values_copy.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(result.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
            }
        }
    }
    Handle::from_handle::<JSArray>(Factory::new_js_array_with_elements_u32(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_handle(copied_elements_values),
        constant_elements_kind,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            copied_elements_values.arrow().arrow(),
        )),
        allocation,
    ))
}

pub unsafe fn create_literal_without_allocation_site<LiteralHelper: Copy>(
    isolate: *mut Isolate,
    description: Handle<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject>
where
    LiteralHelper: Create,
{
    MaybeDirectHandle::from_handle::<JSObject>(<LiteralHelper as Create>::create(
        isolate,
        description,
        flags,
        AllocationType::Young,
    ))
}

pub unsafe fn create_literal<LiteralHelper: Copy>(
    isolate: *mut Isolate,
    maybe_vector: Handle<HeapObject>,
    literals_index: i32,
    description: Handle<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject>
where
    LiteralHelper: Create,
{
    if !is_feedback_vector_heap_object(maybe_vector.deref_heap_object()) {
        return create_literal_without_allocation_site::<LiteralHelper>(isolate, description, flags);
    }
    let vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
    let literals_slot = FeedbackVector::to_slot(literals_index as isize);
    let _cmp = cmp_lt_impl_i32_u32(
        literals_slot.to_int(),
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FeedbackVector::length(vector.arrow().arrow())),
    );
    rt::check!(_cmp, v8_fatal, c"literals_slot.ToInt() < vector->length().value()");
    let literal_site = Handle::<Object>::with_object_object(
        cast::<TaggedMaybeObject, TaggedObject, Object, UnionHeapObject>(FeedbackVector::get(
            vector.arrow().arrow(),
            literals_slot,
        )),
        isolate,
    );
    let site: Handle<AllocationSite>;
    let boilerplate: Handle<JSObject>;
    if has_boilerplate(DirectHandle::<Object>::from_handle(literal_site)) {
        site = cast::<Handle<Object>, Handle<AllocationSite>, AllocationSite, Object>(literal_site);
        boilerplate = Handle::<JSObject>::with_object(AllocationSite::boilerplate(site.arrow().arrow()), isolate);
    } else {
        // Eagerly create AllocationSites for literals that contain an Array.
        let needs_initial_allocation_site = (flags & AggregateLiteralFlags::NeedsInitialAllocationSite as i32) != 0;
        if !needs_initial_allocation_site && is_uninitialized_literal_site(literal_site.deref_object()) {
            pre_initialize_literal_site(DirectHandle::<FeedbackVector>::from_handle(vector), literals_slot);
            return create_literal_without_allocation_site::<LiteralHelper>(isolate, description, flags);
        } else {
            boilerplate = <LiteralHelper as Create>::create(isolate, description, flags, AllocationType::Old);
        }
        // Install AllocationSite objects.
        let mut creation_context = AllocationSiteCreationContext::new(isolate);
        site = AllocationSiteCreationContext::enter_new_scope(&raw mut creation_context);
        if deep_walk(boilerplate, &raw mut creation_context).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        AllocationSiteCreationContext::exit_scope(
            &raw mut creation_context,
            DirectHandle::<AllocationSite>::from_handle(site),
            DirectHandle::<JSObject>::from_handle(boilerplate),
        );
        FeedbackVector::synchronized_set(
            vector.arrow().arrow(),
            literals_slot,
            TaggedMaybeObject::from_tagged::<AllocationSite>(site.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    let track_allocation_site = (flags & AggregateLiteralFlags::DisableAllocationSiteTracking as i32) == 0;
    // Copy the existing boilerplate.
    let mut usage_context = AllocationSiteUsageContext::new(isolate, site, track_allocation_site);
    AllocationSiteUsageContext::enter_new_scope(&raw mut usage_context);
    let copy = deep_copy(boilerplate, &raw mut usage_context);
    copy
}

pub unsafe fn instantiate_if_shared_function_info(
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
    if !try_cast_object_direct_handle::<SharedFunctionInfo, (), (), (), ()>(value, &raw mut shared) {
        return value;
    }
    if !(*V8_FLAGS.p()).proto_assign_seq_lazy_func_opt.to_bool() || !is_in_range(*current_slot, 0, MAX_UINT16) {
        let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
            <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_u32(
                feedback_cell_array.arrow().arrow().arrow()
                    as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                *current_slot as u32,
            ),
            isolate,
        );
        {
            rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
            value = DirectHandle::<Object>::from_handle_js_function(JSFunctionBuilder::build(
                JSFunctionBuilder::set_allocation_type(
                    JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                    AllocationType::Young,
                ),
            ));
        }
        *current_slot = (*current_slot).wrapping_add(1);
        return value;
    }
    let proto_map = direct_handle_tagged::<Tagged<Map>, Map>(
        HeapObject::map(js_proto.arrow().arrow().arrow() as *const HeapObject),
        isolate,
    );
    let mut closure_info = <Tagged<PrototypeSharedClosureInfo>>::new();
    if Map::try_get_prototype_shared_closure_info(proto_map.arrow().arrow().arrow(), &raw mut closure_info) {
        // We already have closure infos on this prototype, this means we
        // already called set_prototype_properties on it and some closures were
        // set up. We can only take the lazy closure path if the context
        // is the same.
        if PrototypeSharedClosureInfo::context(closure_info.arrow()).base.base.eq(context.deref().base.base)
            && object_boilerplate_description.deref().base.base.eq(PrototypeSharedClosureInfo::boilerplate_description(
                closure_info.arrow(),
            )
            .base
            .base)
        {
            // fast path
            SharedFunctionInfo::set_feedback_slot(shared.arrow().arrow().arrow(), *current_slot as u16);
        } else {
            // not lazy allocation
            let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
                <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_u32(
                    feedback_cell_array.arrow().arrow().arrow()
                        as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                    *current_slot as u32,
                ),
                isolate,
            );
            {
                rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
                value = DirectHandle::<Object>::from_handle_js_function(JSFunctionBuilder::build(
                    JSFunctionBuilder::set_allocation_type(
                        JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                        AllocationType::Young,
                    ),
                ));
            }
        }
    } else {
        // We do not have closure_info
        let val = Factory::new_prototype_shared_closure_info(
            Isolate::factory(isolate),
            DirectHandle::<ObjectBoilerplateDescription>::from_handle(object_boilerplate_description),
            context,
            feedback_cell_array,
        )
        .deref();
        Map::set_prototype_shared_closure_info(proto_map.arrow().arrow().arrow(), val);
        SharedFunctionInfo::set_feedback_slot(shared.arrow().arrow().arrow(), *current_slot as u16);
    }
    *current_slot = (*current_slot).wrapping_add(1);
    value
}

pub unsafe fn runtime_create_object_literal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_create_object_literal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_object_literal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = args.at::<HeapObject>(0);
    let literals_index = args.tagged_index_value_at(1);
    let description = args.at::<ObjectBoilerplateDescription>(2);
    let flags = args.smi_value_at(3);
    return_result_or_failure_3!(
        create_literal::<ObjectLiteralHelper>(
            isolate,
            maybe_vector,
            literals_index,
            Handle::<HeapObject>::from_handle::<ObjectBoilerplateDescription>(description),
            flags
        ),
        isolate
    );
}

pub unsafe fn set_prototype_properties_slow(
    isolate: *mut Isolate,
    context: DirectHandle<Context>,
    obj: DirectHandle<UnionHeapNumberBigInt>,
    object_boilerplate_description: Handle<ObjectBoilerplateDescription>,
    feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
    current_slot: *mut i32,
    start_index: i32,
) -> MaybeDirectHandle<Object> {
    let mut result = MaybeDirectHandle::<Object>::new();
    let length =
        ObjectBoilerplateDescription::boilerplate_properties_count(object_boilerplate_description.arrow().arrow());
    for index in start_index..length {
        let mut proto = DirectHandle::<Object>::new();
        if !Runtime::get_object_property(
            isolate,
            obj,
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<UnionHeapNumberBigInt>::new(),
            std::ptr::null_mut::<bool>(),
        )
        .to(&raw mut proto)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let key = DirectHandle::<Object>::with_object_object(
            ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow(), index).base,
            isolate,
        );
        let mut value = DirectHandle::<Object>::with_object_object(
            ObjectBoilerplateDescription::value(object_boilerplate_description.arrow().arrow(), index),
            isolate,
        );
        let mut shared = DirectHandle::<SharedFunctionInfo>::new();
        if try_cast_object_direct_handle::<SharedFunctionInfo, (), (), (), ()>(value, &raw mut shared) {
            let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
                <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_u32(
                    feedback_cell_array.arrow().arrow().arrow()
                        as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                    {
                        let v = *current_slot;
                        *current_slot = v.wrapping_add(1);
                        v
                    } as u32,
                ),
                isolate,
            );
            {
                rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
                value = DirectHandle::<Object>::from_handle_js_function(JSFunctionBuilder::build(
                    JSFunctionBuilder::set_allocation_type(
                        JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                        AllocationType::Young,
                    ),
                ));
            }
        }
        if Runtime::set_object_property(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(proto),
            key,
            value,
            StoreOrigin::Named,
            nothing_should_throw(),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        result = MaybeDirectHandle::<Object>::from_direct_handle(value);
    }
    MaybeDirectHandle::from_direct_handle(result.to_handle_checked())
}

pub unsafe fn is_default_function_prototype(js_proto: DirectHandle<JSObject>, isolate: *mut Isolate) -> bool {
    // Object function prototype's map.
    let proto_map = HeapObject::map(js_proto.arrow().arrow().arrow() as *const HeapObject);
    // Check that the prototype is a plain JSObject with no elements.
    if Map::instance_type(proto_map.arrow()) != instance_types::JS_OBJECT_TYPE {
        return false;
    }
    if JSObject::elements(js_proto.arrow().arrow().arrow()).base.base.ne(ReadOnlyRoots::from_isolate(isolate)
        .empty_fixed_array()
        .base
        .base
        .base)
    {
        return false;
    }
    // Check that given function.prototype object has a default initial state:
    // it's extensible.
    if !Map::is_extensible(proto_map.arrow()) {
        return false;
    }
    // it's in dictionary mode.
    if !Map::is_dictionary_map(proto_map.arrow()) {
        return false;
    }
    // it has exactly one "constructor" property installed.
    if HashTableBase::number_of_elements(
        JSReceiver::property_dictionary(js_proto.arrow().arrow().arrow() as *const JSReceiver).arrow()
            as *const HashTableBase,
    ) != 1
    {
        return false;
    }
    if HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
        DirectHandle<Name>,
        { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        BaseNameDictionaryShape,
        BaseNameDictionaryShape,
    >(
        JSReceiver::property_dictionary(js_proto.arrow().arrow().arrow() as *const JSReceiver).arrow()
            as *mut HashTable<NameDictionary, NameDictionaryShape>,
        isolate,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::constructor_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .is_not_found()
    {
        return false;
    }
    // its prototype is the original and unmodified Object.prototype object.
    if HeapObject::map(Map::prototype(proto_map.arrow()).base.arrow())
        .base
        .base
        .ne(Isolate::object_function_prototype_map(isolate).deref().base.base)
    {
        return false;
    }
    true
}

pub unsafe fn runtime_set_prototype_properties(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_set_prototype_properties_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_prototype_properties_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    let obj = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0)); // acc JS Object
    let object_boilerplate_description = args.at::<ObjectBoilerplateDescription>(1);
    let feedback_cell_array =
        DirectHandle::<ClosureFeedbackCellArray>::from_handle(args.at::<ClosureFeedbackCellArray>(2));
    let mut current_slot = args.smi_value_at(3);
    let start_slot = current_slot;
    // Proxy and any non-function not welcome
    if !is_js_function(obj.deref_3().base) {
        return_result_or_failure!(
            result,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                &raw mut current_slot,
                0
            ),
            isolate
        );
    }
    let acc_fun =
        cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<JSFunction>, JSFunction, UnionHeapNumberBigInt>(obj);
    if !JSFunction::has_prototype_slot(acc_fun.arrow().arrow().arrow())
        || !JSFunction::has_prototype_property(acc_fun.arrow().arrow().arrow())
    {
        return_result_or_failure!(
            result,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                &raw mut current_slot,
                0
            ),
            isolate
        );
    }
    let prototype = JSFunction::get_function_prototype(isolate, acc_fun);
    if is_null_object(prototype.deref_object()) {
        return_result_or_failure!(
            result,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                &raw mut current_slot,
                0
            ),
            isolate
        );
    }
    let mut js_proto = DirectHandle::<JSObject>::new();
    if !try_cast_object_direct_handle::<JSObject, (), (), (), ()>(prototype, &raw mut js_proto) {
        return_result_or_failure!(
            result,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                &raw mut current_slot,
                0
            ),
            isolate
        );
    }
    // Use the slow path for exotic receivers, interceptors, or access checks.
    let js_proto_map = HeapObject::map(js_proto.arrow().arrow().arrow() as *const HeapObject);
    if is_custom_elements_receiver_map(js_proto_map)
        || is_js_typed_array_map(js_proto_map)
        || Map::is_access_check_needed(js_proto_map.arrow())
        || Map::has_named_interceptor(js_proto_map.arrow())
        || Map::has_indexed_interceptor(js_proto_map.arrow())
        || !JSObject::is_extensible(isolate, js_proto)
    {
        return_result_or_failure!(
            result,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                &raw mut current_slot,
                0
            ),
            isolate
        );
    }
    let is_default_func_prototype = is_default_function_prototype(js_proto, isolate);
    // It should now be safe to perform a fast merge
    let mut result = MaybeDirectHandle::<Object>::new();
    let length =
        ObjectBoilerplateDescription::boilerplate_properties_count(object_boilerplate_description.arrow().arrow());
    if is_default_func_prototype {
        for index in 0..length {
            let key = DirectHandle::<Object>::with_object_object(
                ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow(), index).base,
                isolate,
            );
            let mut value = DirectHandle::<Object>::with_object_object(
                ObjectBoilerplateDescription::value(object_boilerplate_description.arrow().arrow(), index),
                isolate,
            );
            value = instantiate_if_shared_function_info(
                context,
                isolate,
                js_proto,
                value,
                feedback_cell_array,
                object_boilerplate_description,
                start_slot,
                &raw mut current_slot,
            );
            let name = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(key);
            rt::local!(
                it = LookupIterator::construct(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(js_proto),
                    DirectHandle::<Name>::from_direct_handle(name),
                    LookupIteratorConfiguration::OWN
                )
            );
            if is_shared_function_info(value.deref_object()) {
                let accessor_info = DirectHandle::<AccessorInfo>::from_handle(Factory::lazy_closure_accessor(
                    Isolate::factory(isolate),
                ));
                if JSObject::set_accessor(js_proto, DirectHandle::<Name>::from_direct_handle(name), accessor_info, NONE)
                    .is_empty()
                {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            } else if Object::transition_and_write_data_property(
                it,
                value,
                NONE,
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                StoreOrigin::Named,
            )
            .is_empty()
            {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
            result = MaybeDirectHandle::<Object>::from_direct_handle(value);
        }
    } else {
        // Make sure None of the keys we are writing to are setters/getters
        // TODO(rherouart): if prototype is empty we can skip these checks
        for index in 0..length {
            let key = DirectHandle::<Object>::with_object_object(
                ObjectBoilerplateDescription::name(object_boilerplate_description.arrow().arrow(), index).base,
                isolate,
            );
            let mut value = DirectHandle::<Object>::with_object_object(
                ObjectBoilerplateDescription::value(object_boilerplate_description.arrow().arrow(), index),
                isolate,
            );
            check!(is_name(key.deref_object()), c"IsName(*key)");
            rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(js_proto),
                    *lookup_key,
                    LookupIteratorConfiguration::PROTOTYPE_CHAIN
                )
            );
            let it_state = LookupIterator::state(it);
            if !matches!(it_state, LookupIteratorState::NOT_FOUND)
                && (!matches!(it_state, LookupIteratorState::DATA) || LookupIterator::is_read_only(it))
            {
                return_result_or_failure!(
                    set_prototype_properties_slow(
                        isolate,
                        context,
                        obj,
                        object_boilerplate_description,
                        feedback_cell_array,
                        &raw mut current_slot,
                        index
                    ),
                    isolate
                );
            }
            if matches!(it_state, LookupIteratorState::DATA)
                && LookupIterator::holder_is_receiver_or_hidden_prototype(it)
            {
                let mut shared = DirectHandle::<SharedFunctionInfo>::new();
                if try_cast_object_direct_handle::<SharedFunctionInfo, (), (), (), ()>(value, &raw mut shared) {
                    // If we were to set an existing property to a SharedFunctionInfo,
                    // there would be the risk of it being returned from IC without being
                    // instantiated.
                    let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
                        <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_u32(
                            feedback_cell_array.arrow().arrow().arrow()
                                as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                            current_slot as u32,
                        ),
                        isolate,
                    );
                    {
                        rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
                        value = DirectHandle::<Object>::from_handle_js_function(JSFunctionBuilder::build(
                            JSFunctionBuilder::set_allocation_type(
                                JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                                AllocationType::Young,
                            ),
                        ));
                    }
                    current_slot = current_slot.wrapping_add(1);
                }
                LookupIterator::update_protector(
                    it,
                    MaybeDirectHandle::<Object>::new(),
                    MaybeDirectHandle::<Object>::new(),
                );
                maybe_return!(
                    Object::set_data_property(it, value),
                    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
                );
            } else {
                value = instantiate_if_shared_function_info(
                    context,
                    isolate,
                    js_proto,
                    value,
                    feedback_cell_array,
                    object_boilerplate_description,
                    start_slot,
                    &raw mut current_slot,
                );
                if is_shared_function_info(value.deref_object()) {
                    let accessor_info = DirectHandle::<AccessorInfo>::from_handle(Factory::lazy_closure_accessor(
                        Isolate::factory(isolate),
                    ));
                    // Unlike SetDataProperty/TransitionAndWriteDataProperty, set_accessor
                    // doesn't invalidate protectors, so do it here for e.g. `then` or
                    // `next` added to a watched prototype.
                    LookupIterator::update_protector(
                        it,
                        MaybeDirectHandle::<Object>::new(),
                        MaybeDirectHandle::<Object>::new(),
                    );
                    if JSObject::set_accessor(
                        js_proto,
                        cast::<DirectHandle<Object>, DirectHandle<Name>, Name, Object>(key),
                        accessor_info,
                        NONE,
                    )
                    .is_empty()
                    {
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                } else if Object::transition_and_write_data_property(
                    it,
                    value,
                    NONE,
                    just_move::<ShouldThrow>(ShouldThrow::DontThrow),
                    StoreOrigin::Named,
                )
                .is_empty()
                {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            }
            result = MaybeDirectHandle::<Object>::from_direct_handle(value);
        }
    }
    result.to_handle_checked().deref_object()
}

pub unsafe fn runtime_create_array_literal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_create_array_literal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_array_literal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = args.at::<HeapObject>(0);
    let literals_index = args.tagged_index_value_at(1);
    let elements = args.at::<ArrayBoilerplateDescription>(2);
    let flags = args.smi_value_at(3);
    return_result_or_failure_3!(
        create_literal::<ArrayLiteralHelper>(
            isolate,
            maybe_vector,
            literals_index,
            Handle::<HeapObject>::from_handle::<ArrayBoilerplateDescription>(elements),
            flags
        ),
        isolate
    );
}

pub unsafe fn runtime_create_regexp_literal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_create_regexp_literal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_regexp_literal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_vector = args.at::<HeapObject>(0);
    let index = args.tagged_index_value_at(1);
    let pattern = DirectHandle::<String>::from_handle(args.at::<String>(2));
    let flags = args.smi_value_at(3);
    if is_undefined(maybe_vector.deref_heap_object()) {
        // We don't have a vector; don't create a boilerplate, simply construct a
        // plain JSRegExp instance and return it.
        let mut result = DirectHandle::<JSRegExp>::new();
        if !JSRegExp::make(
            isolate,
            pattern,
            <Flags<JSRegExpFlag, u32>>::with_mask(flags as u32),
            JSRegExp::NO_BACKTRACK_LIMIT,
        )
        .to(&raw mut result)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    let vector = cast::<Handle<HeapObject>, Handle<FeedbackVector>, FeedbackVector, HeapObject>(maybe_vector);
    let literal_slot = FeedbackVector::to_slot(index as isize);
    let literal_site = DirectHandle::<Object>::with_object_object(
        cast::<TaggedMaybeObject, TaggedObject, Object, UnionHeapObject>(FeedbackVector::get(
            vector.arrow().arrow(),
            literal_slot,
        )),
        isolate,
    );
    // This function must not be called when a boilerplate already exists (if it
    // exists, callers should instead copy the boilerplate into a new JSRegExp
    // instance).
    check!(!has_boilerplate(literal_site), c"!HasBoilerplate(literal_site)");
    let mut regexp_instance = DirectHandle::<JSRegExp>::new();
    assign_return_failure_on_exception!(
        &raw mut regexp_instance,
        JSRegExp::make(
            isolate,
            pattern,
            <Flags<JSRegExpFlag, u32>>::with_mask(flags as u32),
            JSRegExp::NO_BACKTRACK_LIMIT
        ),
        isolate
    );
    // JSRegExp literal sites are initialized in a two-step process:
    // Uninitialized-Preinitialized, and Preinitialized-Initialized.
    if is_uninitialized_literal_site(literal_site.deref_object()) {
        pre_initialize_literal_site(DirectHandle::<FeedbackVector>::from_handle(vector), literal_slot);
        return TaggedObject::from_tagged_impl(regexp_instance.deref().base.base);
    }
    let data = DirectHandle::<RegExpData>::with_object(
        JSRegExp::data(regexp_instance.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
        isolate,
    );
    let boilerplate = FactoryBase::<Factory>::new_regexp_boilerplate_description::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        data,
        Smi::from_int(JSRegExp::flags(regexp_instance.arrow().arrow().arrow()).to_u32() as i32),
    );
    FeedbackVector::synchronized_set(
        vector.arrow().arrow(),
        literal_slot,
        TaggedMaybeObject::from_tagged::<RegExpBoilerplateDescription>(boilerplate.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(regexp_instance.deref().base.base)
}
