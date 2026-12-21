// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/protectors-inl.h, src/execution/protectors.cc, src/execution/protectors.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::casting::cast;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protectors {
    pub _empty: u8,
}

impl Protectors {
    pub const PROTECTOR_VALID: i32 = 1;

    pub const PROTECTOR_INVALID: i32 = 0;

    #[inline]
    pub unsafe fn is_array_buffer_detaching_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(
            isolate.root(RootIndex::ArrayBufferDetachingProtector),
        );
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_array_buffer_mutable_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::ArrayBufferMutableProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_array_iterator_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::ArrayIteratorProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_array_species_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::ArraySpeciesProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_is_concat_spreadable_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::IsConcatSpreadableProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_map_iterator_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::MapIteratorProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_mega_dom_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::MegaDOMProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_date_time_configuration_change_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(
            isolate.root(RootIndex::NoDateTimeConfigurationChangeProtector),
        );
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_elements_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::NoElementsProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    pub unsafe fn is_no_elements_intact_raw(p0: *mut Isolate) -> bool { Self::is_no_elements_intact(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn is_no_profiling_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::NoProfilingProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_no_undetectable_objects_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(
            isolate.root(RootIndex::NoUndetectableObjectsProtector),
        );
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_number_string_not_regexp_like_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(
            isolate.root(RootIndex::NumberStringNotRegexpLikeProtector),
        );
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_hook_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::PromiseHookProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_resolve_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::PromiseResolveProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_species_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::PromiseSpeciesProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_promise_then_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::PromiseThenProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_regexp_species_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::RegExpSpeciesProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_set_iterator_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::SetIteratorProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_string_iterator_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::StringIteratorProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_string_length_overflow_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::StringLengthProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_string_wrapper_to_primitive_intact(isolate: Ptr<Isolate>) -> bool {
        let cell = cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(
            isolate.root(RootIndex::StringWrapperToPrimitiveProtector),
        );
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }

    #[inline]
    pub unsafe fn is_typed_array_species_lookup_chain_intact(isolate: Ptr<Isolate>) -> bool {
        let cell =
            cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(isolate.root(RootIndex::TypedArraySpeciesProtector));
        is_smi_object(cell.value()) && Smi::to_int(cell.value()) == Self::PROTECTOR_VALID
    }
}

pub unsafe fn trace_protector_invalidation(protector_name: Ptr<i8>) {
    // DCHECK(v8_flags.trace_protector_invalidation);
    // DCHECK(v8_flags.trace_protector_invalidation);
    // TODO(jgruber): Remove the PrintF once tracing can output to stdout.
    printf(c"Invalidating protector cell %s\n".p(), rt::va!(protector_name));
}

impl Protectors {
    pub unsafe fn invalidate_array_buffer_detaching(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_buffer_detaching_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArrayBufferDetaching".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedArrayBufferDetachingProtector);
        isolate.factory().array_buffer_detaching_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_array_buffer_detaching_intact(isolate));
    }

    pub unsafe fn invalidate_array_buffer_mutable(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_buffer_mutable_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArrayBufferMutable".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedArrayBufferMutableProtector);
        isolate.factory().array_buffer_mutable_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_array_buffer_mutable_intact(isolate));
    }

    pub unsafe fn invalidate_array_iterator_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArrayIteratorLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedArrayIteratorLookupChainProtector);
        isolate.factory().array_iterator_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_array_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_array_species_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_array_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"ArraySpeciesLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedArraySpeciesLookupChainProtector);
        isolate.factory().array_species_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_array_species_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_is_concat_spreadable_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_is_concat_spreadable_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"IsConcatSpreadableLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedIsConcatSpreadableLookupChainProtector);
        isolate.factory().is_concat_spreadable_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_is_concat_spreadable_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_map_iterator_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_map_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"MapIteratorLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedMapIteratorLookupChainProtector);
        isolate.factory().map_iterator_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_map_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_mega_dom(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_mega_dom_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"MegaDOM".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedMegaDOMProtector);
        isolate.factory().mega_dom_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_mega_dom_intact(isolate));
    }

    pub unsafe fn invalidate_no_date_time_configuration_change(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_date_time_configuration_change_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoDateTimeConfigurationChange".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedNoDateTimeConfigurationChangeProtector);
        isolate.factory().no_date_time_configuration_change_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_no_date_time_configuration_change_intact(isolate));
    }

    pub unsafe fn invalidate_no_elements(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_elements_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoElements".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedNoElementsProtector);
        isolate.factory().no_elements_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_no_elements_intact(isolate));
    }

    pub unsafe fn invalidate_no_profiling(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_profiling_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoProfiling".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedNoProfilingProtector);
        isolate.factory().no_profiling_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_no_profiling_intact(isolate));
    }

    pub unsafe fn invalidate_no_undetectable_objects(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_no_undetectable_objects_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NoUndetectableObjects".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedNoUndetectableObjectsProtector);
        isolate.factory().no_undetectable_objects_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_no_undetectable_objects_intact(isolate));
    }

    pub unsafe fn invalidate_number_string_not_regexp_like(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_number_string_not_regexp_like_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"NumberStringNotRegexpLike".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedNumberStringNotRegexpLikeProtector);
        isolate.factory().number_string_not_regexp_like_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_number_string_not_regexp_like_intact(isolate));
    }

    pub unsafe fn invalidate_promise_hook(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_hook_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseHook".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedPromiseHookProtector);
        isolate.factory().promise_hook_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_promise_hook_intact(isolate));
    }

    pub unsafe fn invalidate_promise_resolve_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_resolve_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseResolveLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedPromiseResolveLookupChainProtector);
        isolate.factory().promise_resolve_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_promise_resolve_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_promise_species_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseSpeciesLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedPromiseSpeciesLookupChainProtector);
        isolate.factory().promise_species_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_promise_species_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_promise_then_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_promise_then_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"PromiseThenLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedPromiseThenLookupChainProtector);
        isolate.factory().promise_then_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_promise_then_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_regexp_species_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_regexp_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"RegExpSpeciesLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedRegExpSpeciesLookupChainProtector);
        isolate.factory().regexp_species_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_regexp_species_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_set_iterator_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_set_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"SetIteratorLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedSetIteratorLookupChainProtector);
        isolate.factory().set_iterator_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_set_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_string_iterator_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_string_iterator_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"StringIteratorLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedStringIteratorLookupChainProtector);
        isolate.factory().string_iterator_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_string_iterator_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_string_length_overflow_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_string_length_overflow_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"StringLengthOverflowLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedStringLengthOverflowLookupChainProtector);
        isolate.factory().string_length_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_string_length_overflow_lookup_chain_intact(isolate));
    }

    pub unsafe fn invalidate_string_wrapper_to_primitive(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_string_wrapper_to_primitive_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"StringWrapperToPrimitive".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedStringWrapperToPrimitiveProtector);
        isolate.factory().string_wrapper_to_primitive_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_string_wrapper_to_primitive_intact(isolate));
    }

    pub unsafe fn invalidate_typed_array_species_lookup_chain(isolate: Ptr<Isolate>) {
        // DCHECK(is_smi(isolate->factory()->cell()->value()));
        rt::dcheck!(Self::is_typed_array_species_lookup_chain_intact(isolate));
        if V8_FLAGS.trace_protector_invalidation.to_value() {
            trace_protector_invalidation(c"TypedArraySpeciesLookupChain".p());
        }
        isolate.count_usage(UseCounterFeature::InvalidatedTypedArraySpeciesLookupChainProtector);
        isolate.factory().typed_array_species_protector().invalidate_protector(isolate);
        rt::dcheck!(!Self::is_typed_array_species_lookup_chain_intact(isolate));
    }
}
