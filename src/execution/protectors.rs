// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/protectors-inl.h, src/execution/protectors.cc, src/execution/protectors.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::utils::printf;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protectors {
    pub _empty: u8,
}

impl Protectors {
    pub const PROTECTOR_VALID: i32 = 1;

    pub const PROTECTOR_INVALID: i32 = 0;

    #[inline]
    pub unsafe fn is_array_buffer_detaching_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::ArrayBufferDetachingProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_array_buffer_mutable_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::ArrayBufferMutableProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_array_iterator_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::ArrayIteratorProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_array_species_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::ArraySpeciesProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_is_concat_spreadable_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::IsConcatSpreadableProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_map_iterator_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::MapIteratorProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_mega_dom_intact(isolate: *mut Isolate) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(isolate, RootIndex::MegaDOMProtector));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_date_time_configuration_change_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::NoDateTimeConfigurationChangeProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_elements_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::NoElementsProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_profiling_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::NoProfilingProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_undetectable_objects_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::NoUndetectableObjectsProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_number_string_not_regexp_like_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::NumberStringNotRegexpLikeProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_hook_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::PromiseHookProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_resolve_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::PromiseResolveProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_species_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::PromiseSpeciesProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_then_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::PromiseThenProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_regexp_species_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::RegExpSpeciesProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_set_iterator_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::SetIteratorProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_string_iterator_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::StringIteratorProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_string_length_overflow_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::StringLengthProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_string_wrapper_to_primitive_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::StringWrapperToPrimitiveProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_typed_array_species_lookup_chain_intact(isolate: *mut Isolate) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(Isolate::root(
            isolate,
            RootIndex::TypedArraySpeciesProtector,
        ));
        is_smi_object(PropertyCell::value(cell.arrow()))
            && Smi::to_int(PropertyCell::value(cell.arrow())) == Self::PROTECTOR_VALID
    }
}

pub unsafe fn trace_protector_invalidation(protector_name: *const i8) {
    // DCHECK(v8_flags.trace_protector_invalidation);
    // DCHECK(v8_flags.trace_protector_invalidation);
    // TODO(jgruber): Remove the PrintF once tracing can output to stdout.
    printf(c"Invalidating protector cell %s\n".as_ptr(), rt::va!(protector_name));
}

impl Protectors {
    pub unsafe fn invalidate_array_buffer_detaching(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_buffer_detaching_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArrayBufferDetaching".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedArrayBufferDetachingProtector);
        PropertyCell::invalidate_protector(
            Factory::array_buffer_detaching_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_array_buffer_detaching_intact(isolate));
    }

    pub unsafe fn invalidate_array_buffer_mutable(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_buffer_mutable_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArrayBufferMutable".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedArrayBufferMutableProtector);
        PropertyCell::invalidate_protector(
            Factory::array_buffer_mutable_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_array_buffer_mutable_intact(isolate));
    }

    pub unsafe fn invalidate_array_iterator_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArrayIteratorLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedArrayIteratorLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::array_iterator_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_array_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_array_species_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArraySpeciesLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedArraySpeciesLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::array_species_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_array_species_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_is_concat_spreadable_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_is_concat_spreadable_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"IsConcatSpreadableLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedIsConcatSpreadableLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::is_concat_spreadable_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_is_concat_spreadable_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_map_iterator_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_map_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"MapIteratorLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedMapIteratorLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::map_iterator_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_map_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_mega_dom(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_mega_dom_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"MegaDOM".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedMegaDOMProtector);
        PropertyCell::invalidate_protector(
            Factory::mega_dom_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_mega_dom_intact(isolate));
    }

    pub unsafe fn invalidate_no_date_time_configuration_change(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_date_time_configuration_change_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoDateTimeConfigurationChange".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedNoDateTimeConfigurationChangeProtector);
        PropertyCell::invalidate_protector(
            Factory::no_date_time_configuration_change_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_no_date_time_configuration_change_intact(isolate));
    }

    pub unsafe fn invalidate_no_elements(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_elements_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoElements".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedNoElementsProtector);
        PropertyCell::invalidate_protector(
            Factory::no_elements_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_no_elements_intact(isolate));
    }

    pub unsafe fn invalidate_no_profiling(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_profiling_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoProfiling".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedNoProfilingProtector);
        PropertyCell::invalidate_protector(
            Factory::no_profiling_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_no_profiling_intact(isolate));
    }

    pub unsafe fn invalidate_no_undetectable_objects(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_undetectable_objects_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoUndetectableObjects".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedNoUndetectableObjectsProtector);
        PropertyCell::invalidate_protector(
            Factory::no_undetectable_objects_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_no_undetectable_objects_intact(isolate));
    }

    pub unsafe fn invalidate_number_string_not_regexp_like(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_number_string_not_regexp_like_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NumberStringNotRegexpLike".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedNumberStringNotRegexpLikeProtector);
        PropertyCell::invalidate_protector(
            Factory::number_string_not_regexp_like_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_number_string_not_regexp_like_intact(isolate));
    }

    pub unsafe fn invalidate_promise_hook(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_hook_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseHook".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedPromiseHookProtector);
        PropertyCell::invalidate_protector(
            Factory::promise_hook_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_promise_hook_intact(isolate));
    }

    pub unsafe fn invalidate_promise_resolve_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_resolve_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseResolveLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedPromiseResolveLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::promise_resolve_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_promise_resolve_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_promise_species_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseSpeciesLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedPromiseSpeciesLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::promise_species_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_promise_species_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_promise_then_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_then_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseThenLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedPromiseThenLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::promise_then_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_promise_then_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_regexp_species_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_regexp_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"RegExpSpeciesLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedRegExpSpeciesLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::regexp_species_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_regexp_species_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_set_iterator_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_set_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"SetIteratorLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedSetIteratorLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::set_iterator_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_set_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_string_iterator_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_string_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"StringIteratorLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedStringIteratorLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::string_iterator_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_string_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_string_length_overflow_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_string_length_overflow_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"StringLengthOverflowLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedStringLengthOverflowLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::string_length_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_string_length_overflow_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_string_wrapper_to_primitive(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_string_wrapper_to_primitive_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"StringWrapperToPrimitive".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedStringWrapperToPrimitiveProtector);
        PropertyCell::invalidate_protector(
            Factory::string_wrapper_to_primitive_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_string_wrapper_to_primitive_intact(isolate));
    }

    pub unsafe fn invalidate_typed_array_species_lookup_chain(isolate: *mut Isolate) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_typed_array_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"TypedArraySpeciesLookupChain".as_ptr());
        }
        Isolate::count_usage(isolate, UseCounterFeature::InvalidatedTypedArraySpeciesLookupChainProtector);
        PropertyCell::invalidate_protector(
            Factory::typed_array_species_protector(Isolate::factory(isolate)).arrow().arrow(),
            isolate,
        );
        rt::dcheck!(!Self::is_typed_array_species_lookup_chain_intact(isolate));
    }
}
