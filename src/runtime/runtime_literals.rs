// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-literals.cc

use crate::instance_types;
use crate::include::v8_maybe::{just, nothing};
use crate::src::ast::ast::{AggregateLiteralFlags, ObjectLiteral};
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, unimplemented, unreachable, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::{
    AllocationType, HeapObjectReferenceType, MAX_UINT16, MinimumCapacity, NewJSObjectType, RELEASE_STORE, ShouldThrow,
    StoreOrigin,
};
use crate::src::copies::base::logging::cmp_lt_impl_i32_u32;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, StackLimitCheck, assign_return_failure_on_exception, assign_return_on_exception_3,
    assign_return_on_exception_6, maybe_return, return_on_exception, return_result_or_failure,
    return_result_or_failure_2, return_result_or_failure_3,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmiInternalizedString, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::allocation_site_scopes::{AllocationSiteContext, AllocationSiteUsageContext};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    CastTraitsHeapObject, CastTraitsImpl, cast, try_cast_direct_handle, try_cast_heap_object_handle, try_cast_object,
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
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{BaseShape, HashTable};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    CastTraitsArrayBoilerplateDescription, HeapObject, is_array_boilerplate_description,
    is_array_boilerplate_description_heap_object, is_feedback_vector_heap_object, is_internalized_string,
    is_js_array_heap_object, is_js_function, is_js_object, is_name, is_object_boilerplate_description,
    is_object_boilerplate_description_heap_object, is_shared_function_info, is_uninitialized_heap_number,
};
use crate::src::objects::instance_type::is_js_typed_array_map;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_data_object_builder::{HeapNumberMode, JSDataObjectBuilder};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsJSObject, CastTraitsObjectBoilerplateDescription, CastTraitsSharedFunctionInfo, Object, WriteBarrierMode,
    is_custom_elements_receiver_map,
};
use crate::src::objects::oddball_predicates::{is_any_hole_heap_object, is_null_object, is_undefined};
use crate::src::objects::property_details::{NONE, PropertyConstness, PropertyDetails, PropertyKind};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, MaybeObject, Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::check::sbxcheck_lt;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{FeedbackSlot, printf};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::elements_kind::is_smi_or_object_elements_kind, src::objects::heap_object::is_context_heap_object,
    src::objects::oddball_predicates::is_the_hole_object,
};

pub unsafe fn is_uninitialized_literal_site(literal_site: TaggedObject) -> bool { literal_site.eq(Smi::zero().base) }

pub unsafe fn has_boilerplate(literal_site: DirectHandle<Object, Handle<Object>>) -> bool {
    !is_smi_object(literal_site.deref_object())
}

pub unsafe fn pre_initialize_literal_site(vector: DirectHandle<FeedbackVector>, slot: FeedbackSlot) {
    vector.synchronized_set(
        slot,
        TaggedUnion::from_tagged_smi(Smi::from_int(1)),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectWalkVisitor<ContextObject> {
    pub site_context: Ptr<ContextObject>,
}

impl<ContextObject: Copy> JSObjectWalkVisitor<ContextObject> {
    #[inline]
    pub unsafe fn new(site_context: Ptr<ContextObject>) -> Self { Self { site_context } }

    #[inline]
    pub unsafe fn site_context(&self) -> Ptr<ContextObject> { self.site_context }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.site_context().cast::<AllocationSiteContext>().isolate() }
}

impl JSObjectWalkVisitor<AllocationSiteCreationContext> {
    #[inline]
    pub unsafe fn visit_element_or_property(
        &self,
        object: DirectHandle<JSObject>,
        value: Handle_2<JSObject>,
    ) -> MaybeHandle<JSObject> {
        // Dont create allocation sites for nested object literals
        if !is_js_array_heap_object(value.deref().base) {
            return self.structure_walk(value);
        }
        let current_site = <DirectHandle<AllocationSite>>::from_handle(self.site_context().enter_new_scope());
        let copy_of_value = self.structure_walk(value);
        self.site_context().exit_scope(current_site, DirectHandle::from_handle(value));
        copy_of_value
    }

    pub unsafe fn structure_walk(&self, object: Handle_2<JSObject>) -> MaybeHandle<JSObject> {
        let isolate = self.isolate();
        let copying = AllocationSiteCreationContext::COPYING;
        let check = StackLimitCheck::new(isolate);
        if check.has_overflowed() {
            isolate.stack_overflow();
            return MaybeHandle::new();
        }
        if object.map().is_deprecated() {
            let _mutex_guard = rt::scoped(MutexGuard::new(isolate.boilerplate_migration_access()));
            JSObject::migrate_instance(isolate, DirectHandle::from_handle(object));
        }
        let copy = object;
        // DCHECK(copying || copy.is_identical_to(object));
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !is_js_array_heap_object(copy.deref().base) {
            if copy.has_fast_properties() {
                let descriptors =
                    <DirectHandle<DescriptorArray>>::with_object(copy.map().instance_descriptors(), isolate);
                let range = copy.map().iterate_own_descriptors();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let i = begin.deref();
                    let details = descriptors.get_details(i);
                    // DCHECK_EQ(PropertyLocation::kField, details.location());
                    // DCHECK_EQ(PropertyKind::Data, details.kind());
                    let index = FieldIndex::for_details(copy.map(), details);
                    let raw = copy.raw_fast_property_at(index).base;
                    if is_js_object(raw) {
                        let mut value =
                            Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                        assign_return_on_exception_3!(
                            value.p(),
                            self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                        );
                        if copying {
                            copy.fast_property_at_put(
                                index,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().is_double() {
                        let mut value: Handle<Union<HeapNumber, UninitializedHeapNumber>> =
                            if is_uninitialized_heap_number(raw) {
                                Handle::<Union<HeapNumber, UninitializedHeapNumber>>::from_handle(
                                    isolate.factory().new_uninitialized_heap_number(),
                                )
                            } else {
                                let bits = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(raw).value_as_bits();
                                Handle::<Union<HeapNumber, UninitializedHeapNumber>>::from_handle(
                                    isolate
                                        .factory()
                                        .new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(bits),
                                )
                            };
                        copy.fast_property_at_put(
                            index,
                            TaggedObject::from_tagged_impl(value.deref_2().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    begin.inc();
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by deep_walk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::migrate_instance.
                let dict = <DirectHandle<NameDictionary>>::with_object(copy.property_dictionary(), isolate);
                let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                >(isolate, dict);
                let key_indices_len = *Ptr::to(&mut key_indices.ulength()).value_move();
                for i in 0..key_indices_len {
                    let key_index = InternalIndex::new(Smi::to_int(key_indices.get(i)) as usize);
                    let raw = dict.value_at(key_index);
                    if !is_js_object(raw) {
                        continue;
                    }
                    // DCHECK(is_name(dict->KeyAt(key_index)));
                    let mut value = Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                    assign_return_on_exception_3!(
                        value.p(),
                        self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                    );
                    if copying {
                        dict.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(key_index, TaggedObject::from_tagged_impl(value.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *Ptr::to(&mut copy.elements().ulength()).value_move() == 0 {
                return MaybeHandle::from_handle(copy);
            }
        }
        // Deep copy own elements.
        match copy.get_elements_kind() {
            ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                let elements = <DirectHandle<FixedArray>>::with_object(
                    cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(copy.elements()),
                    isolate,
                );
                let elements_len = *Ptr::to(&mut elements.ulength()).value_move();
                if !elements.map().base.base.eq(ReadOnlyRoots::from_isolate(isolate)
                    .fixed_cow_array_map()
                    .base
                    .base
                    .base)
                {
                    for i in 0..elements_len {
                        let raw = elements.get(i);
                        if !is_js_object(raw) {
                            continue;
                        }
                        let mut value =
                            Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                        assign_return_on_exception_3!(
                            value.p(),
                            self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                        );
                        if copying {
                            elements.set_value(
                                i,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                DEFAULT_MODE,
                            );
                        }
                    }
                }
            }
            ElementsKind::DICTIONARY_ELEMENTS => {
                let element_dictionary =
                    <DirectHandle<NumberDictionary>>::with_object(copy.element_dictionary(), isolate);
                let range = element_dictionary.iterate_entries();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    'next: {
                        let i = begin.deref();
                        let raw = element_dictionary.value_at(i);
                        if !is_js_object(raw) {
                            break 'next;
                        }
                        let mut value =
                            Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                        assign_return_on_exception_3!(
                            value.p(),
                            self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                        );
                        if copying {
                            element_dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(i, TaggedObject::from_tagged_impl(value.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                        }
                    }
                    begin.inc();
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
        MaybeHandle::from_handle(copy)
    }
}

impl JSObjectWalkVisitor<AllocationSiteUsageContext> {
    #[inline]
    pub unsafe fn visit_element_or_property(
        &self,
        object: DirectHandle<JSObject>,
        value: Handle_2<JSObject>,
    ) -> MaybeHandle<JSObject> {
        // Dont create allocation sites for nested object literals
        if !is_js_array_heap_object(value.deref().base) {
            return self.structure_walk(value);
        }
        <DirectHandle<AllocationSite>>::from_handle(self.site_context().enter_new_scope());
        let copy_of_value = self.structure_walk(value);
        copy_of_value
    }

    pub unsafe fn structure_walk(&self, object: Handle_2<JSObject>) -> MaybeHandle<JSObject> {
        let isolate = self.isolate();
        let copying = AllocationSiteUsageContext::COPYING;
        let check = StackLimitCheck::new(isolate);
        if check.has_overflowed() {
            isolate.stack_overflow();
            return MaybeHandle::new();
        }
        if object.map().is_deprecated() {
            let _mutex_guard = rt::scoped(MutexGuard::new(isolate.boilerplate_migration_access()));
            JSObject::migrate_instance(isolate, DirectHandle::from_handle(object));
        }
        // JSFunction objects are not allowed to be in normal boilerplates at all.
        // DCHECK(!is_js_function(*object));
        let mut site_to_pass = <DirectHandle<AllocationSite>>::new();
        if self.site_context().should_track_allocation_site(DirectHandle::from_handle(object)) {
            site_to_pass = self.site_context().current();
        }
        let copy =
            isolate.factory().copy_js_object_with_allocation_site(DirectHandle::from_handle(object), site_to_pass);
        // DCHECK(copying || copy.is_identical_to(object));
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Deep copy own properties. Arrays only have 1 property "length".
        if !is_js_array_heap_object(copy.deref().base) {
            if copy.has_fast_properties() {
                let descriptors =
                    <DirectHandle<DescriptorArray>>::with_object(copy.map().instance_descriptors(), isolate);
                let range = copy.map().iterate_own_descriptors();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let i = begin.deref();
                    let details = descriptors.get_details(i);
                    // DCHECK_EQ(PropertyLocation::kField, details.location());
                    // DCHECK_EQ(PropertyKind::Data, details.kind());
                    let index = FieldIndex::for_details(copy.map(), details);
                    let raw = copy.raw_fast_property_at(index).base;
                    if is_js_object(raw) {
                        let mut value =
                            Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                        assign_return_on_exception_3!(
                            value.p(),
                            self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                        );
                        if copying {
                            copy.fast_property_at_put(
                                index,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            );
                        }
                    } else if copying && details.representation().is_double() {
                        let mut value: Handle<Union<HeapNumber, UninitializedHeapNumber>> =
                            if is_uninitialized_heap_number(raw) {
                                Handle::<Union<HeapNumber, UninitializedHeapNumber>>::from_handle(
                                    isolate.factory().new_uninitialized_heap_number(),
                                )
                            } else {
                                let bits = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(raw).value_as_bits();
                                Handle::<Union<HeapNumber, UninitializedHeapNumber>>::from_handle(
                                    isolate
                                        .factory()
                                        .new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(bits),
                                )
                            };
                        copy.fast_property_at_put(
                            index,
                            TaggedObject::from_tagged_impl(value.deref_2().base.base),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    begin.inc();
                }
            } else {
                // Iterate in enumeration order so traversal stays in sync with the
                // nested AllocationSite list built by deep_walk if a fast boilerplate is
                // later normalized to a NameDictionary by JSObject::migrate_instance.
                let dict = <DirectHandle<NameDictionary>>::with_object(copy.property_dictionary(), isolate);
                let key_indices = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::iteration_indices::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                >(isolate, dict);
                let key_indices_len = *Ptr::to(&mut key_indices.ulength()).value_move();
                for i in 0..key_indices_len {
                    let key_index = InternalIndex::new(Smi::to_int(key_indices.get(i)) as usize);
                    let raw = dict.value_at(key_index);
                    if !is_js_object(raw) {
                        continue;
                    }
                    // DCHECK(is_name(dict->KeyAt(key_index)));
                    let mut value = Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                    assign_return_on_exception_3!(
                        value.p(),
                        self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                    );
                    if copying {
                        dict.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(key_index, TaggedObject::from_tagged_impl(value.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                }
            }
            // Assume non-arrays don't end up having elements.
            if *Ptr::to(&mut copy.elements().ulength()).value_move() == 0 {
                return MaybeHandle::from_handle(copy);
            }
        }
        // Deep copy own elements.
        match copy.get_elements_kind() {
            ElementsKind::PACKED_ELEMENTS
            | ElementsKind::PACKED_FROZEN_ELEMENTS
            | ElementsKind::PACKED_SEALED_ELEMENTS
            | ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_FROZEN_ELEMENTS
            | ElementsKind::HOLEY_SEALED_ELEMENTS
            | ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS
            | ElementsKind::HOLEY_ELEMENTS => {
                let elements = <DirectHandle<FixedArray>>::with_object(
                    cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(copy.elements()),
                    isolate,
                );
                let elements_len = *Ptr::to(&mut elements.ulength()).value_move();
                if !elements.map().base.base.eq(ReadOnlyRoots::from_isolate(isolate)
                    .fixed_cow_array_map()
                    .base
                    .base
                    .base)
                {
                    for i in 0..elements_len {
                        let raw = elements.get(i);
                        if !is_js_object(raw) {
                            continue;
                        }
                        let mut value =
                            Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                        assign_return_on_exception_3!(
                            value.p(),
                            self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                        );
                        if copying {
                            elements.set_value(
                                i,
                                TaggedObject::from_tagged_impl(value.deref().base.base),
                                DEFAULT_MODE,
                            );
                        }
                    }
                }
            }
            ElementsKind::DICTIONARY_ELEMENTS => {
                let element_dictionary =
                    <DirectHandle<NumberDictionary>>::with_object(copy.element_dictionary(), isolate);
                let range = element_dictionary.iterate_entries();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    'next: {
                        let i = begin.deref();
                        let raw = element_dictionary.value_at(i);
                        if !is_js_object(raw) {
                            break 'next;
                        }
                        let mut value =
                            Handle_2::with_object(cast::<JSObject, Object, _, Tagged<JSObject>>(raw), isolate);
                        assign_return_on_exception_3!(
                            value.p(),
                            self.visit_element_or_property(DirectHandle::from_handle(copy), value)
                        );
                        if copying {
                            element_dictionary.value_at_put::<{ HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }, { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX }, { NumberDictionary::ENTRY_VALUE_INDEX }>(i, TaggedObject::from_tagged_impl(value.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                        }
                    }
                    begin.inc();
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
        MaybeHandle::from_handle(copy)
    }
}

/// AllocationSiteCreationContext aids in the creation of AllocationSites to
/// accompany object literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteCreationContext {
    pub base: AllocationSiteContext,
}

rt::derives!(AllocationSiteCreationContext, base: AllocationSiteContext);

impl AllocationSiteCreationContext {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { base: AllocationSiteContext::new(isolate) } }

    #[inline]
    pub unsafe fn enter_new_scope(&self) -> Handle_2<AllocationSite> {
        let scope_site: Handle_2<AllocationSite>;
        if self.top().is_null() {
            // We are creating the top level AllocationSite as opposed to a nested
            // AllocationSite.
            self.initialize_traversal(self.isolate().factory().new_allocation_site());
            scope_site = Handle_2::with_object(self.top().deref(), self.isolate());
            if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_value() {
                printf(
                    c"*** Creating top level AllocationSite %p\n".p(),
                    rt::va!(Ptr::new(scope_site.ptr() as *mut rt::c_void)),
                );
            }
        } else {
            // DCHECK(!current().is_null());
            scope_site = self.isolate().factory().new_allocation_site();
            if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_value() {
                printf(
                    c"*** Creating nested AllocationSite (top, current, new) (%p, %p, %p)\n".p(),
                    rt::va!(
                        Ptr::new(self.top().ptr() as *mut rt::c_void),
                        Ptr::new(self.current().ptr() as *mut rt::c_void),
                        Ptr::new(scope_site.ptr() as *mut rt::c_void)
                    ),
                );
            }
            self.current()
                .set_nested_site(TaggedUnion::from_tagged(scope_site.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            self.update_current_site(scope_site.deref());
        }
        rt::dcheck!(!scope_site.base.is_null());
        scope_site
    }

    #[inline]
    pub unsafe fn exit_scope(&self, scope_site: DirectHandle<AllocationSite>, object: DirectHandle<JSObject>) {
        if object.is_null() {
            return;
        }
        scope_site.set_boilerplate(object.deref(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        if FlagValues::TRACE_CREATION_ALLOCATION_SITES.to_value() {
            let top_level = !scope_site.is_null() && self.top().is_identical_to_direct_handle(scope_site);
            if top_level {
                printf(
                    c"*** Setting AllocationSite %p transition_info %p\n".p(),
                    rt::va!(Ptr::new(scope_site.ptr() as *mut rt::c_void), Ptr::new(object.ptr() as *mut rt::c_void)),
                );
            } else {
                printf(
                    c"*** Setting AllocationSite (%p, %p) transition_info %p\n".p(),
                    rt::va!(
                        Ptr::new(self.top().ptr() as *mut rt::c_void),
                        Ptr::new(scope_site.ptr() as *mut rt::c_void),
                        Ptr::new(object.ptr() as *mut rt::c_void)
                    ),
                );
            }
        }
    }

    pub const COPYING: bool = false;
}

pub unsafe fn deep_walk(
    object: Handle_2<JSObject>,
    site_context: Ptr<AllocationSiteCreationContext>,
) -> MaybeDirectHandle<JSObject> {
    let v = JSObjectWalkVisitor::new(site_context);
    let result = MaybeDirectHandle::from_maybe_handle(v.structure_walk(object));
    // DCHECK(!result.ToHandle(&for_assert) || for_assert.is_identical_to(object));
    result
}

pub unsafe fn deep_copy(
    object: Handle_2<JSObject>,
    site_context: Ptr<AllocationSiteUsageContext>,
) -> MaybeDirectHandle<JSObject> {
    let v = JSObjectWalkVisitor::new(site_context);
    let copy = MaybeDirectHandle::from_maybe_handle(v.structure_walk(object));
    // DCHECK(!copy.ToHandle(&for_assert) || !for_assert.is_identical_to(object));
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
        isolate: Ptr<Isolate>,
        description: Handle_2<HeapObject>,
        flags: i32,
        allocation: AllocationType,
    ) -> Handle_2<JSObject> {
        let object_boilerplate_description =
            cast::<ObjectBoilerplateDescription, HeapObject, _, Handle_2<ObjectBoilerplateDescription>>(description);
        create_object_literal(isolate, DirectHandle::from_handle(object_boilerplate_description), flags, allocation)
    }
}

rt::forward!(ObjectLiteralHelper as Create: create(isolate: Ptr<Isolate>, description: Handle_2<HeapObject>, flags: i32, allocation: AllocationType) -> Handle_2<JSObject> = Self::create);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteralHelper {
    pub _empty: u8,
}

impl ArrayLiteralHelper {
    #[inline]
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        description: Handle_2<HeapObject>,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle_2<JSObject> {
        let array_boilerplate_description =
            cast::<ArrayBoilerplateDescription, HeapObject, _, Handle_2<ArrayBoilerplateDescription>>(description);
        create_array_literal(isolate, DirectHandle::from_handle(array_boilerplate_description), allocation)
    }
}

rt::forward!(ArrayLiteralHelper as Create: create(isolate: Ptr<Isolate>, description: Handle_2<HeapObject>, flags_not_used: i32, allocation: AllocationType) -> Handle_2<JSObject> = Self::create);

pub unsafe fn create_object_literal_with_null_proto(
    isolate: Ptr<Isolate>,
    object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    flags: i32,
    allocation: AllocationType,
) -> Handle_2<JSObject> {
    let native_context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let use_fast_elements = (flags & ObjectLiteral::FAST_ELEMENTS as i32) != 0;
    let number_of_properties = object_boilerplate_description.backing_store_size();
    // Ignoring number_of_properties for force dictionary map with
    // __proto__:null.
    let map =
        direct_handle_tagged::<Map, _, Handle_2<Map>>(native_context.slow_object_with_null_prototype_map(), isolate);
    let boilerplate = isolate.factory().new_fast_or_slow_js_object_from_map_with_number_of_slow_properties(
        map,
        number_of_properties,
        allocation,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    );
    // Normalize the elements of the boilerplate to save space if needed.
    if !use_fast_elements {
        JSObject::normalize_elements(isolate, DirectHandle::from_handle(boilerplate));
    }
    // TODO(leszeks): This path could be faster, e.g. we could populate the
    // property dictionary directly.
    let length = object_boilerplate_description.boilerplate_properties_count();
    for index in 0..length {
        let key = DirectHandleSmiInternalizedString::with_object(object_boilerplate_description.name(index), isolate);
        let mut value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            object_boilerplate_description.value(index),
            isolate,
        );
        let mut ho_value = <DirectHandle<HeapObject>>::new();
        if try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<HeapObject>,
            CastTraitsHeapObject,
            CastTraitsHeapObject,
            (),
            _,
            _,
        >(value, ho_value.p())
        {
            let mut array_desc = <DirectHandle<ArrayBoilerplateDescription>>::new();
            if try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedHeapObject,
                CastTraitsImpl<ArrayBoilerplateDescription>,
                CastTraitsArrayBoilerplateDescription,
                CastTraitsArrayBoilerplateDescription,
                (),
                _,
                _,
            >(ho_value, array_desc.p())
            {
                value = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(create_array_literal(
                    isolate, array_desc, allocation,
                ));
            } else {
                let mut obj_desc = <DirectHandle<ObjectBoilerplateDescription>>::new();
                if try_cast_direct_handle::<
                    _,
                    _,
                    _,
                    _,
                    TaggedHeapObject,
                    CastTraitsImpl<ObjectBoilerplateDescription>,
                    CastTraitsObjectBoilerplateDescription,
                    CastTraitsObjectBoilerplateDescription,
                    (),
                    _,
                    _,
                >(ho_value, obj_desc.p())
                {
                    value = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(create_object_literal(
                        isolate,
                        obj_desc,
                        obj_desc.flags(),
                        allocation,
                    ));
                }
            }
        }
        let mut element_index: u32 = 0;
        if Object::to_array_index(key.deref().base, element_index.p()) {
            // Array index (uint32).
            JSObject::set_own_element_ignore_attributes(
                DirectHandle::from_handle(boilerplate),
                element_index as usize,
                value,
                NONE,
            )
            .check();
        } else {
            let name = <DirectHandle<String>>::from_direct_handle_internalized_string(cast::<
                InternalizedString,
                Union3<Smi, InternalizedString, HeapNumber>,
                _,
                _,
            >(key));
            // DCHECK(!name->as_array_index(&element_index));
            JSObject::set_own_property_ignore_attributes(
                DirectHandle::from_handle(boilerplate),
                DirectHandle::from_direct_handle(name),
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
    pub isolate: Ptr<Isolate>,
    pub allocation: AllocationType,
    pub i: i32,
    pub start: i32,
    pub length: i32,
    pub materialized_values: SmallVector<Handle<Object>, 4>,
}

impl ObjectBoilerplateDescriptionIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.materialized_values.destroy(); }
}

/// Helper class for revisiting values already iterated by this iterator, in
/// particular avoiding re-materialising nested values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RevisitValueIterator {
    pub object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    pub materialized_values_it: Ptr<Handle<Object>>,
    pub materialized_values_end: Ptr<Handle<Object>>,
    pub isolate: Ptr<Isolate>,
    pub i: i32,
    pub length: i32,
}

impl RevisitValueIterator {
    #[inline]
    pub unsafe fn get_next(&self) -> TaggedObject {
        // DCHECK(is_internalized_string(object_boilerplate_description->name(i)));
        let mut value = self.object_boilerplate_description.value(self.i);
        // Potentially re-use an already materialized value.
        if is_array_boilerplate_description(value) || is_object_boilerplate_description(value) {
            sbxcheck_lt!(
                self.materialized_values_it,
                self.materialized_values_end,
                c"materialized_values_it < materialized_values_end"
            );
            let v = self.materialized_values_it;
            self.m().materialized_values_it = v.add(1);
            value = (*v).deref_object();
        }
        // Advance to the next string name.
        self.m().i = self.i.wrapping_add(1);
        while self.i < self.length {
            if is_internalized_string(self.object_boilerplate_description.name(self.i).base) {
                break;
            }
            self.m().i = self.i.wrapping_add(1);
        }
        value
    }
}

impl ObjectBoilerplateDescriptionIterator {
    pub const MAY_HAVE_DUPLICATE_KEYS: bool = false;

    #[inline]
    pub unsafe fn construct(
        &self,
        object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
        isolate: Ptr<Isolate>,
        allocation: AllocationType,
    ) {
        self.m().object_boilerplate_description = object_boilerplate_description;
        self.m().isolate = isolate;
        self.m().allocation = allocation;
        self.m().i = 0;
        self.m().start = 0;
        self.m().length = self.object_boilerplate_description.boilerplate_properties_count();
        self.m().materialized_values = rt::zeroed!(SmallVector<Handle<Object>, 4>);
        self.materialized_values.construct();
        while self.i < self.length {
            if is_internalized_string(object_boilerplate_description.name(self.i).base) {
                break;
            }
            self.m().i = self.i.wrapping_add(1);
        }
        self.m().start = self.i;
    }

    #[inline]
    pub unsafe fn get_key(&self) -> Handle_2<InternalizedString> {
        handle(
            cast::<InternalizedString, Union3<Smi, InternalizedString, HeapNumber>, _, Tagged<InternalizedString>>(
                self.object_boilerplate_description.name(self.i),
            ),
            self.isolate,
        )
    }

    #[inline]
    pub unsafe fn get_value(&self, will_revisit: bool) -> Handle<Object> {
        let mut value =
            Handle::<Object>::with_object_object(self.object_boilerplate_description.value(self.i), self.isolate);
        let mut ho_value = Handle_2::<HeapObject>::new();
        if try_cast_object::<_, CastTraitsImpl<HeapObject>, CastTraitsHeapObject>(value, ho_value.p()) {
            let mut array_desc = Handle_2::<ArrayBoilerplateDescription>::new();
            if try_cast_heap_object_handle::<_, CastTraitsArrayBoilerplateDescription>(ho_value, array_desc.p()) {
                value = Handle::<Object>::from_handle(create_array_literal(
                    self.isolate,
                    DirectHandle::from_handle(array_desc),
                    self.allocation,
                ));
                if will_revisit {
                    self.materialized_values.push_back(value);
                }
            } else {
                let mut obj_desc = Handle_2::<ObjectBoilerplateDescription>::new();
                if try_cast_heap_object_handle::<_, CastTraitsObjectBoilerplateDescription>(ho_value, obj_desc.p()) {
                    value = Handle::<Object>::from_handle(create_object_literal(
                        self.isolate,
                        DirectHandle::from_handle(obj_desc),
                        obj_desc.flags(),
                        self.allocation,
                    ));
                    if will_revisit {
                        self.materialized_values.push_back(value);
                    }
                }
            }
        }
        value
    }

    #[inline]
    pub unsafe fn advance(&self) {
        if self.i >= self.length {
            return;
        }
        self.m().i = self.i.wrapping_add(1);
        while self.i < self.length {
            if is_internalized_string(self.object_boilerplate_description.name(self.i).base) {
                break;
            }
            self.m().i = self.i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.i >= self.length }

    #[inline]
    pub unsafe fn revisit_values(&self) -> RevisitValueIterator {
        let mut v = rt::room!(RevisitValueIterator);
        v.object_boilerplate_description = self.object_boilerplate_description;
        v.materialized_values_it = self.materialized_values.begin_mut();
        v.materialized_values_end = self.materialized_values.end_mut();
        v.isolate = self.isolate;
        v.i = self.start;
        v.length = v.object_boilerplate_description.boilerplate_properties_count();
        v
    }
}

impl rt::Destroy for ObjectBoilerplateDescriptionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectBoilerplateDescriptionIterator) {
        ObjectBoilerplateDescriptionIterator::destroy(&*this)
    }
}

pub unsafe fn create_object_literal(
    isolate: Ptr<Isolate>,
    object_boilerplate_description: DirectHandle<ObjectBoilerplateDescription>,
    flags: i32,
    allocation: AllocationType,
) -> Handle_2<JSObject> {
    <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    let has_null_prototype = (flags & ObjectLiteral::HAS_NULL_PROTOTYPE as i32) != 0;
    if has_null_prototype {
        return create_object_literal_with_null_proto(isolate, object_boilerplate_description, flags, allocation);
    }
    // Fast path using manual elements initialisation and JSDataObjectBuilder.

    let use_fast_elements = (flags & ObjectLiteral::FAST_ELEMENTS as i32) != 0;
    let number_of_properties = object_boilerplate_description.backing_store_size();
    let length = object_boilerplate_description.boilerplate_properties_count();
    // First iterate to count the elements and find the max element index.
    // TODO(leszeks): We could already at parse-time figure out if there are any
    // elements and avoid this step.
    let mut element_count: i32 = 0;
    let mut max_element_index: u32 = 0;
    for i in 0..length {
        let mut element_index: u32 = 0;
        if Object::to_array_index(object_boilerplate_description.name(i).base, element_index.p()) {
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
            <DirectHandle<FixedArray>>::from_handle(
                isolate.factory().new_fixed_array_with_holes(max_element_index.wrapping_add(1), AllocationType::Young),
            )
        } else {
            <DirectHandle<FixedArray>>::from_handle(isolate.factory().empty_fixed_array())
        }
    } else {
        elements_kind = ElementsKind::DICTIONARY_ELEMENTS;
        <DirectHandle<FixedArray>>::from_handle_number_dictionary(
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
        if !Object::to_array_index(object_boilerplate_description.name(i).base, element_index.p()) {
            continue;
        }
        let mut value =
            direct_handle_tagged::<Object, _, Handle<Object>>(object_boilerplate_description.value(i), isolate);
        let mut ho_value = <DirectHandle<HeapObject>>::new();
        if try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<HeapObject>,
            CastTraitsHeapObject,
            CastTraitsHeapObject,
            (),
            _,
            _,
        >(value, ho_value.p())
        {
            let mut array_desc = <DirectHandle<ArrayBoilerplateDescription>>::new();
            if try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedHeapObject,
                CastTraitsImpl<ArrayBoilerplateDescription>,
                CastTraitsArrayBoilerplateDescription,
                CastTraitsArrayBoilerplateDescription,
                (),
                _,
                _,
            >(ho_value, array_desc.p())
            {
                value = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(create_array_literal(
                    isolate, array_desc, allocation,
                ));
            } else {
                let mut obj_desc = <DirectHandle<ObjectBoilerplateDescription>>::new();
                if try_cast_direct_handle::<
                    _,
                    _,
                    _,
                    _,
                    TaggedHeapObject,
                    CastTraitsImpl<ObjectBoilerplateDescription>,
                    CastTraitsObjectBoilerplateDescription,
                    CastTraitsObjectBoilerplateDescription,
                    (),
                    _,
                    _,
                >(ho_value, obj_desc.p())
                {
                    value = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(create_object_literal(
                        isolate,
                        obj_desc,
                        obj_desc.flags(),
                        allocation,
                    ));
                }
            }
        }
        if use_fast_elements {
            elements.set_value(element_index, value.deref_object(), DEFAULT_MODE);
        } else {
            let dict = cast::<NumberDictionary, FixedArray, _, DirectHandle<NumberDictionary>>(elements);
            let details =
                PropertyDetails::with_kind_and_constness(PropertyKind::Data, NONE, PropertyConstness::Const, 0);
            Dictionary::<NumberDictionary, NumberDictionaryShape>::unchecked_add::<
                _,
                _,
                NumberDictionaryBaseShape,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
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
        let dict = cast::<NumberDictionary, FixedArray, _, DirectHandle<NumberDictionary>>(elements);
        dict.set_initial_number_of_elements(element_count);
        dict.update_max_number_key(max_element_index, DirectHandle::from_handle(Handle_2::<JSObject>::null()));
    }
    // Finally, use JSDataObjectBuilder to build the object itself.
    rt::local!(
        builder = JSDataObjectBuilder::construct(
            isolate,
            elements_kind,
            number_of_properties,
            DirectHandle::new(),
            HeapNumberMode::NormalHeapNumbers
        )
    );
    rt::object!(
        t = ObjectBoilerplateDescriptionIterator::construct(object_boilerplate_description, isolate, allocation)
    );
    builder.build_from_iterator_object_boilerplate_description_iterator(
        t,
        MaybeDirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(elements),
    )
}

pub unsafe fn create_array_literal(
    isolate: Ptr<Isolate>,
    array_boilerplate_description: DirectHandle<ArrayBoilerplateDescription>,
    allocation: AllocationType,
) -> Handle_2<JSObject> {
    let constant_elements_kind = array_boilerplate_description.elements_kind();
    let constant_elements_values = Handle_2::with_object(array_boilerplate_description.constant_elements(), isolate);
    // Create the JSArray.
    let copied_elements_values: Handle_2<FixedArrayBase>;
    if is_double_elements_kind(constant_elements_kind) {
        copied_elements_values =
            Handle_2::<FixedArrayBase>::from_handle(isolate.factory().copy_fixed_double_array(cast::<
                FixedDoubleArray,
                FixedArrayBase,
                _,
                _,
            >(
                constant_elements_values,
            )));
    } else {
        rt::dcheck!(is_smi_or_object_elements_kind(constant_elements_kind));
        let is_cow = constant_elements_values.map().base.base.eq(ReadOnlyRoots::from_isolate(isolate)
            .fixed_cow_array_map()
            .base
            .base
            .base);
        if is_cow {
            copied_elements_values = constant_elements_values;
        } else {
            let fixed_array_values =
                cast::<FixedArray, FixedArrayBase, _, Handle_2<FixedArray>>(constant_elements_values);
            let fixed_array_values_copy = isolate.factory().copy_fixed_array(fixed_array_values);
            copied_elements_values = Handle_2::<FixedArrayBase>::from_handle(fixed_array_values_copy);
            let fixed_array_values_len = *Ptr::to(&mut fixed_array_values.ulength()).value_move();
            for i in 0..fixed_array_values_len {
                let value = fixed_array_values_copy.get(i);
                let mut value_heap_object = TaggedHeapObject::new();
                if !value.get_heap_object_with_isolate_and_result::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(isolate, value_heap_object.p()) {
                    continue;
                }
                if is_any_hole_heap_object(value_heap_object) {
                    continue;
                }
                if is_array_boilerplate_description_heap_object(value_heap_object) {
                    let _sub_scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate = <DirectHandle<ArrayBoilerplateDescription>>::with_object(
                        cast::<ArrayBoilerplateDescription, HeapObject, _, Tagged<ArrayBoilerplateDescription>>(
                            value_heap_object,
                        ),
                        isolate,
                    );
                    let result =
                        <DirectHandle<JSObject>>::from_handle(create_array_literal(isolate, boilerplate, allocation));
                    fixed_array_values_copy.set_value(
                        i,
                        TaggedObject::from_tagged_impl(result.deref().base.base),
                        DEFAULT_MODE,
                    );
                } else if is_object_boilerplate_description_heap_object(value_heap_object) {
                    let _sub_scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate = <DirectHandle<ObjectBoilerplateDescription>>::with_object(
                        cast::<ObjectBoilerplateDescription, HeapObject, _, Tagged<ObjectBoilerplateDescription>>(
                            value_heap_object,
                        ),
                        isolate,
                    );
                    let result = <DirectHandle<JSObject>>::from_handle(create_object_literal(
                        isolate,
                        boilerplate,
                        boilerplate.flags(),
                        allocation,
                    ));
                    fixed_array_values_copy.set_value(
                        i,
                        TaggedObject::from_tagged_impl(result.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
            }
        }
    }
    Handle_2::from_handle(isolate.factory().new_js_array_with_elements_u32(
        DirectHandle::from_handle(copied_elements_values),
        constant_elements_kind,
        *Ptr::to(&mut copied_elements_values.ulength()).value_move(),
        allocation,
    ))
}

pub trait Create: Sized {
    unsafe fn create(
        isolate: Ptr<Isolate>,
        description: Handle_2<HeapObject>,
        flags_not_used: i32,
        allocation: AllocationType,
    ) -> Handle_2<JSObject>;
}

pub unsafe fn create_literal_without_allocation_site<LiteralHelper: Copy>(
    isolate: Ptr<Isolate>,
    description: Handle_2<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject>
where
    LiteralHelper: Create,
{
    MaybeDirectHandle::from_handle::<JSObject, _>(<LiteralHelper as Create>::create(
        isolate,
        description,
        flags,
        AllocationType::Young,
    ))
}

pub unsafe fn create_literal<LiteralHelper: Copy>(
    isolate: Ptr<Isolate>,
    maybe_vector: Handle_2<HeapObject>,
    literals_index: i32,
    description: Handle_2<HeapObject>,
    flags: i32,
) -> MaybeDirectHandle<JSObject>
where
    LiteralHelper: Create,
{
    if !is_feedback_vector_heap_object(maybe_vector.deref_heap_object()) {
        // DCHECK(IsUndefined(*maybe_vector));
        return create_literal_without_allocation_site::<LiteralHelper>(isolate, description, flags);
    }
    let vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
    let literals_slot = FeedbackVector::to_slot(literals_index as isize);
    let _cmp = cmp_lt_impl_i32_u32(literals_slot.to_int(), *Ptr::to(&mut vector.length()).value_move());
    rt::check!(_cmp, v8_fatal, c"literals_slot.ToInt() < vector->length().value()");
    let literal_site =
        Handle::<Object>::with_object_object(cast::<Object, MaybeObject, _, _>(vector.get(literals_slot)), isolate);
    let site: Handle_2<AllocationSite>;
    let boilerplate: Handle_2<JSObject>;
    if has_boilerplate(DirectHandle::from_handle(literal_site)) {
        site = cast::<AllocationSite, Object, _, Handle_2<AllocationSite>>(literal_site);
        boilerplate = Handle_2::with_object(site.boilerplate(), isolate);
    } else {
        // Eagerly create AllocationSites for literals that contain an Array.
        let needs_initial_allocation_site = (flags & AggregateLiteralFlags::NeedsInitialAllocationSite as i32) != 0;
        if !needs_initial_allocation_site && is_uninitialized_literal_site(literal_site.deref_object()) {
            pre_initialize_literal_site(DirectHandle::from_handle(vector), literals_slot);
            return create_literal_without_allocation_site::<LiteralHelper>(isolate, description, flags);
        } else {
            boilerplate = <LiteralHelper as Create>::create(isolate, description, flags, AllocationType::Old);
        }
        // Install AllocationSite objects.
        let mut creation_context = AllocationSiteCreationContext::new(isolate);
        site = creation_context.enter_new_scope();
        // DCHECK((isolate)->has_exception());
        return_on_exception!(deep_walk(boilerplate, creation_context.p()));
        creation_context.exit_scope(DirectHandle::from_handle(site), DirectHandle::from_handle(boilerplate));
        vector.synchronized_set(
            literals_slot,
            TaggedUnion::from_tagged(site.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    let track_allocation_site = (flags & AggregateLiteralFlags::DisableAllocationSiteTracking as i32) == 0;
    // Copy the existing boilerplate.
    let mut usage_context = AllocationSiteUsageContext::new(isolate, site, track_allocation_site);
    usage_context.enter_new_scope();
    let copy = deep_copy(boilerplate, usage_context.p());
    copy
}

pub unsafe fn instantiate_if_shared_function_info(
    context: DirectHandle<Context>,
    isolate: Ptr<Isolate>,
    js_proto: DirectHandle<JSObject>,
    mut value: DirectHandle<Object, Handle<Object>>,
    feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
    object_boilerplate_description: Handle_2<ObjectBoilerplateDescription>,
    start_slot: i32,
    current_slot: Ptr<i32>,
) -> DirectHandle<Object, Handle<Object>> {
    let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<SharedFunctionInfo>,
        CastTraitsSharedFunctionInfo,
        CastTraitsSharedFunctionInfo,
        (),
        _,
        _,
    >(value, shared.p())
    {
        return value;
    }
    if !V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() || !is_in_range(*current_slot, 0, MAX_UINT16) {
        let feedback_cell =
            <DirectHandle<FeedbackCell>>::with_object(feedback_cell_array.get(*current_slot as u32), isolate);
        {
            rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
            value = DirectHandle::<Object, Handle<Object>>::from_handle_js_function(
                t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build(),
            );
        }
        *current_slot.m() = (*current_slot).wrapping_add(1);
        return value;
    }
    let proto_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(js_proto.map(), isolate);
    let mut closure_info = <Tagged<PrototypeSharedClosureInfo>>::new();
    if proto_map.try_get_prototype_shared_closure_info(closure_info.p()) {
        // We already have closure infos on this prototype, this means we
        // already called set_prototype_properties on it and some closures were
        // set up. We can only take the lazy closure path if the context
        // is the same.
        if closure_info.context().base.base.eq(context.deref().base.base)
            && object_boilerplate_description.deref().base.base.eq(closure_info.boilerplate_description().base.base)
        {
            // fast path
            shared.set_feedback_slot(*current_slot as u16);
        } else {
            // not lazy allocation
            let feedback_cell =
                <DirectHandle<FeedbackCell>>::with_object(feedback_cell_array.get(*current_slot as u32), isolate);
            rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
            value = DirectHandle::<Object, Handle<Object>>::from_handle_js_function(
                t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build(),
            );
        }
    } else {
        // We do not have closure_info
        let val = isolate
            .factory()
            .new_prototype_shared_closure_info(
                DirectHandle::from_handle(object_boilerplate_description),
                context,
                feedback_cell_array,
            )
            .deref();
        proto_map.set_prototype_shared_closure_info(val);
        shared.set_feedback_slot(*current_slot as u16);
    }
    *current_slot.m() = (*current_slot).wrapping_add(1);
    value
}

pub unsafe fn runtime_create_object_literal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_object_literal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_object_literal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(0);
    let literals_index = args.tagged_index_value_at(1);
    let description = args.at::<ObjectBoilerplateDescription, Handle_2<ObjectBoilerplateDescription>>(2);
    let flags = args.smi_value_at(3);
    return_result_or_failure_3!(
        isolate,
        create_literal::<ObjectLiteralHelper>(
            isolate,
            maybe_vector,
            literals_index,
            Handle_2::from_handle(description),
            flags
        )
    );
}

pub unsafe fn set_prototype_properties_slow(
    isolate: Ptr<Isolate>,
    context: DirectHandle<Context>,
    obj: DirectHandle<JSAny, Handle<JSAny>>,
    object_boilerplate_description: Handle_2<ObjectBoilerplateDescription>,
    feedback_cell_array: DirectHandle<ClosureFeedbackCellArray>,
    current_slot: Ptr<i32>,
    start_index: i32,
) -> MaybeDirectHandle<Object> {
    let mut result = MaybeDirectHandle::<Object>::new();
    let length = object_boilerplate_description.boilerplate_properties_count();
    for index in start_index..length {
        let mut proto = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            proto.p(),
            Runtime::get_object_property(
                isolate,
                obj,
                DirectHandle::from_handle_internalized_string(isolate.factory().prototype_string()),
                DirectHandle::new(),
                Ptr::null()
            )
        );
        let key = DirectHandle::<Object, Handle<Object>>::with_object_object(
            object_boilerplate_description.name(index).base,
            isolate,
        );
        let mut value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            object_boilerplate_description.value(index),
            isolate,
        );
        let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
        if try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<SharedFunctionInfo>,
            CastTraitsSharedFunctionInfo,
            CastTraitsSharedFunctionInfo,
            (),
            _,
            _,
        >(value, shared.p())
        {
            let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
                feedback_cell_array.get({
                    let v = *current_slot;
                    *current_slot.m() = v.wrapping_add(1);
                    v
                } as u32),
                isolate,
            );
            rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
            value = DirectHandle::<Object, Handle<Object>>::from_handle_js_function(
                t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build(),
            );
        }
        return_on_exception!(Runtime::set_object_property(
            isolate,
            cast::<JSAny, Object, _, _>(proto),
            key,
            value,
            StoreOrigin::Named,
            nothing::<ShouldThrow>()
        ));
        result = MaybeDirectHandle::from_direct_handle_2(value);
    }
    MaybeDirectHandle::from_direct_handle_2(result.to_handle_checked_2())
}

pub unsafe fn is_default_function_prototype(js_proto: DirectHandle<JSObject>, isolate: Ptr<Isolate>) -> bool {
    // Object function prototype's map.
    let proto_map = js_proto.map();
    // Check that the prototype is a plain JSObject with no elements.
    if proto_map.instance_type() != instance_types::JS_OBJECT_TYPE {
        return false;
    }
    if js_proto.elements().base.base.ne(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base.base) {
        return false;
    }
    // Check that given function.prototype object has a default initial state:
    // it's extensible.
    if !proto_map.is_extensible() {
        return false;
    }
    // it's in dictionary mode.
    if !proto_map.is_dictionary_map() {
        return false;
    }
    // it has exactly one "constructor" property installed.
    if js_proto.property_dictionary().number_of_elements() != 1 {
        return false;
    }
    if js_proto.property_dictionary().find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().constructor_string())).is_not_found() {
        return false;
    }
    // its prototype is the original and unmodified Object.prototype object.
    if proto_map.prototype().base.map().base.base.ne(isolate.object_function_prototype_map().deref().base.base) {
        return false;
    }
    true
}

pub unsafe fn runtime_set_prototype_properties(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_prototype_properties_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_prototype_properties_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let obj = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0)); // acc JS Object
    let object_boilerplate_description =
        args.at::<ObjectBoilerplateDescription, Handle_2<ObjectBoilerplateDescription>>(1);
    let feedback_cell_array = <DirectHandle<ClosureFeedbackCellArray>>::from_handle(
        args.at::<ClosureFeedbackCellArray, Handle_2<ClosureFeedbackCellArray>>(2),
    );
    let mut current_slot = args.smi_value_at(3);
    let start_slot = current_slot;
    // Proxy and any non-function not welcome
    if !is_js_function(obj.deref().base) {
        return_result_or_failure_2!(
            result,
            isolate,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                current_slot.p(),
                0
            )
        );
    }
    let acc_fun = cast::<JSFunction, JSAny, _, DirectHandle<JSFunction>>(obj);
    if !acc_fun.has_prototype_slot() || !acc_fun.has_prototype_property() {
        return_result_or_failure_2!(
            result,
            isolate,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                current_slot.p(),
                0
            )
        );
    }
    let prototype = JSFunction::get_function_prototype(isolate, acc_fun);
    // DCHECK_EQ(*prototype, *Runtime::get_object_property(isolate, obj, isolate->factory()->prototype_string())
    //     .to_handle_checked());
    if is_null_object(prototype.deref_object()) {
        return_result_or_failure_2!(
            result,
            isolate,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                current_slot.p(),
                0
            )
        );
    }
    let mut js_proto = <DirectHandle<JSObject>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSObject>,
        CastTraitsJSObject,
        CastTraitsJSObject,
        (),
        _,
        _,
    >(prototype, js_proto.p())
    {
        return_result_or_failure_2!(
            result,
            isolate,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                current_slot.p(),
                0
            )
        );
    }
    // Use the slow path for exotic receivers, interceptors, or access checks.
    let js_proto_map = js_proto.map();
    if is_custom_elements_receiver_map(js_proto_map)
        || is_js_typed_array_map(js_proto_map)
        || js_proto_map.is_access_check_needed()
        || js_proto_map.has_named_interceptor()
        || js_proto_map.has_indexed_interceptor()
        || !JSObject::is_extensible(isolate, js_proto)
    {
        return_result_or_failure_2!(
            result,
            isolate,
            set_prototype_properties_slow(
                isolate,
                context,
                obj,
                object_boilerplate_description,
                feedback_cell_array,
                current_slot.p(),
                0
            )
        );
    }
    let is_default_func_prototype = is_default_function_prototype(js_proto, isolate);
    // It should now be safe to perform a fast merge
    let mut result = MaybeDirectHandle::<Object>::new();
    let length = object_boilerplate_description.boilerplate_properties_count();
    if is_default_func_prototype {
        for index in 0..length {
            let key = DirectHandle::<Object, Handle<Object>>::with_object_object(
                object_boilerplate_description.name(index).base,
                isolate,
            );
            let mut value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                object_boilerplate_description.value(index),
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
                current_slot.p(),
            );
            let name = cast::<String, Object, _, DirectHandle<String>>(key);
            rt::dcheck!(!Name::is_array_index(&name));
            rt::dcheck!(!is_the_hole_object(value.deref_object()));
            rt::local!(
                it = LookupIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(js_proto),
                    DirectHandle::from_direct_handle(name),
                    LookupIteratorConfiguration::OWN
                )
            );
            if is_shared_function_info(value.deref_object()) {
                let accessor_info =
                    <DirectHandle<AccessorInfo>>::from_handle(isolate.factory().lazy_closure_accessor());
                if JSObject::set_accessor(js_proto, DirectHandle::from_direct_handle(name), accessor_info, NONE)
                    .is_empty()
                {
                    rt::dcheck!(isolate.has_exception());
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            } else if Object::transition_and_write_data_property(
                it,
                value,
                NONE,
                just(ShouldThrow::DontThrow),
                StoreOrigin::Named,
            )
            .is_empty()
            {
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
            result = MaybeDirectHandle::from_direct_handle_2(value);
        }
    } else {
        // Make sure None of the keys we are writing to are setters/getters
        // TODO(rherouart): if prototype is empty we can skip these checks
        for index in 0..length {
            let key = DirectHandle::<Object, Handle<Object>>::with_object_object(
                object_boilerplate_description.name(index).base,
                isolate,
            );
            let mut value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                object_boilerplate_description.value(index),
                isolate,
            );
            check!(is_name(key.deref_object()), c"IsName(*key)");
            rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
            rt::local!(
                it = LookupIterator::construct_with_key(
                    isolate,
                    DirectHandle::from_direct_handle_js_object(js_proto),
                    *lookup_key,
                    LookupIteratorConfiguration::PROTOTYPE_CHAIN
                )
            );
            let it_state = it.state();
            if !matches!(it_state, LookupIteratorState::NOT_FOUND)
                && (!matches!(it_state, LookupIteratorState::DATA) || it.is_read_only())
            {
                return_result_or_failure!(
                    isolate,
                    set_prototype_properties_slow(
                        isolate,
                        context,
                        obj,
                        object_boilerplate_description,
                        feedback_cell_array,
                        current_slot.p(),
                        index
                    )
                );
            }
            rt::dcheck!(!is_the_hole_object(value.deref_object()));
            if matches!(it_state, LookupIteratorState::DATA) && it.holder_is_receiver_or_hidden_prototype() {
                let mut shared = <DirectHandle<SharedFunctionInfo>>::new();
                if try_cast_direct_handle::<
                    _,
                    _,
                    _,
                    _,
                    TaggedObject,
                    CastTraitsImpl<SharedFunctionInfo>,
                    CastTraitsSharedFunctionInfo,
                    CastTraitsSharedFunctionInfo,
                    (),
                    _,
                    _,
                >(value, shared.p())
                {
                    // If we were to set an existing property to a SharedFunctionInfo,
                    // there would be the risk of it being returned from IC without being
                    // instantiated.
                    let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
                        feedback_cell_array.get(current_slot as u32),
                        isolate,
                    );
                    {
                        rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
                        value = DirectHandle::<Object, Handle<Object>>::from_handle_js_function(
                            t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build(),
                        );
                    }
                    current_slot = current_slot.wrapping_add(1);
                }
                it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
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
                    current_slot.p(),
                );
                if is_shared_function_info(value.deref_object()) {
                    let accessor_info =
                        <DirectHandle<AccessorInfo>>::from_handle(isolate.factory().lazy_closure_accessor());
                    // Unlike SetDataProperty/TransitionAndWriteDataProperty, set_accessor
                    // doesn't invalidate protectors, so do it here for e.g. `then` or
                    // `next` added to a watched prototype.
                    it.update_protector(MaybeDirectHandle::new(), MaybeDirectHandle::new());
                    if JSObject::set_accessor(js_proto, cast::<Name, Object, _, _>(key), accessor_info, NONE).is_empty()
                    {
                        rt::dcheck!(isolate.has_exception());
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                } else if Object::transition_and_write_data_property(
                    it,
                    value,
                    NONE,
                    just(ShouldThrow::DontThrow),
                    StoreOrigin::Named,
                )
                .is_empty()
                {
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
            }
            result = MaybeDirectHandle::from_direct_handle_2(value);
        }
    }
    result.to_handle_checked_2().deref_object()
}

pub unsafe fn runtime_create_array_literal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_array_literal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_array_literal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(0);
    let literals_index = args.tagged_index_value_at(1);
    let elements = args.at::<ArrayBoilerplateDescription, Handle_2<ArrayBoilerplateDescription>>(2);
    let flags = args.smi_value_at(3);
    return_result_or_failure_3!(
        isolate,
        create_literal::<ArrayLiteralHelper>(
            isolate,
            maybe_vector,
            literals_index,
            Handle_2::from_handle(elements),
            flags
        )
    );
}

pub unsafe fn runtime_create_regexp_literal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_regexp_literal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_regexp_literal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(0);
    let index = args.tagged_index_value_at(1);
    let pattern = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(2));
    let flags = args.smi_value_at(3);
    if is_undefined(maybe_vector.deref_heap_object()) {
        // We don't have a vector; don't create a boilerplate, simply construct a
        // plain JSRegExp instance and return it.
        let mut result = <DirectHandle<JSRegExp>>::new();
        if !JSRegExp::make(isolate, pattern, Flags::with_mask(flags as u32), JSRegExp::NO_BACKTRACK_LIMIT)
            .to(result.p())
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        rt::dcheck!(!isolate.has_exception());
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    let vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
    let literal_slot = FeedbackVector::to_slot(index as isize);
    let literal_site = DirectHandle::<Object, Handle<Object>>::with_object_object(
        cast::<Object, MaybeObject, _, _>(vector.get(literal_slot)),
        isolate,
    );
    // This function must not be called when a boilerplate already exists (if it
    // exists, callers should instead copy the boilerplate into a new JSRegExp
    // instance).
    check!(!has_boilerplate(literal_site), c"!HasBoilerplate(literal_site)");
    let mut regexp_instance = <DirectHandle<JSRegExp>>::new();
    assign_return_failure_on_exception!(
        isolate,
        regexp_instance.p(),
        JSRegExp::make(isolate, pattern, Flags::with_mask(flags as u32), JSRegExp::NO_BACKTRACK_LIMIT)
    );
    // JSRegExp literal sites are initialized in a two-step process:
    // Uninitialized-Preinitialized, and Preinitialized-Initialized.
    if is_uninitialized_literal_site(literal_site.deref_object()) {
        pre_initialize_literal_site(DirectHandle::from_handle(vector), literal_slot);
        return TaggedObject::from_tagged_impl(regexp_instance.deref().base.base);
    }
    let data = <DirectHandle<RegExpData>>::with_object(
        regexp_instance.data(IsolateForSandbox::from_isolate(isolate)),
        isolate,
    );
    let boilerplate = isolate.factory().new_regexp_boilerplate_description::<Isolate>(
        data,
        Smi::from_int(regexp_instance.flags().to_mask_type() as i32),
    );
    vector.synchronized_set(
        literal_slot,
        TaggedUnion::from_tagged(boilerplate.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // DCHECK(has_boilerplate(direct_handle(Cast<Object>(vector->Get(literal_slot)), isolate)));
    TaggedObject::from_tagged_impl(regexp_instance.deref().base.base)
}
