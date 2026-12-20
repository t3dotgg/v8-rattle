// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/protectors-inl.h, src/execution/protectors.cc, src/execution/protectors.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::root_index;
use crate::src::utils::utils::PrintF;

impl Protectors {
    #[inline]
    pub unsafe fn IsArrayBufferDetachingIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kArrayBufferDetachingProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsArrayBufferMutableIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kArrayBufferMutableProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsArrayIteratorLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kArrayIteratorProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsArraySpeciesLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kArraySpeciesProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsIsConcatSpreadableLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kIsConcatSpreadableProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsMapIteratorLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kMapIteratorProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsMegaDOMIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kMegaDOMProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsNoDateTimeConfigurationChangeIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kNoDateTimeConfigurationChangeProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsNoElementsIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kNoElementsProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsNoProfilingIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kNoProfilingProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsNoUndetectableObjectsIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kNoUndetectableObjectsProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsNumberStringNotRegexpLikeIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kNumberStringNotRegexpLikeProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsPromiseHookIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kPromiseHookProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsPromiseResolveLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kPromiseResolveProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsPromiseSpeciesLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kPromiseSpeciesProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsPromiseThenLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kPromiseThenProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsRegExpSpeciesLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kRegExpSpeciesProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsSetIteratorLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kSetIteratorProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsStringIteratorLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kStringIteratorProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsStringLengthOverflowLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kStringLengthProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsStringWrapperToPrimitiveIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kStringWrapperToPrimitiveProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }

    #[inline]
    pub unsafe fn IsTypedArraySpeciesLookupChainIntact(isolate: *mut Isolate) -> bool {
        let cell = internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            Isolate::root(isolate, root_index::kTypedArraySpeciesProtector),
            SourceLocation::CurrentIfDebug(),
        );
        IsSmi_Tagged_Object(PropertyCell::value(cell.op_arrow()))
            && Smi::ToInt(PropertyCell::value(cell.op_arrow())) == Self::kProtectorValid
    }
}

pub unsafe fn TraceProtectorInvalidation(protector_name: *const i8) {
    // TODO(jgruber): Remove the PrintF once tracing can output to stdout.
    PrintF(c"Invalidating protector cell %s\n".as_ptr(), rt::va!(protector_name));
}

impl Protectors {
    pub unsafe fn InvalidateArrayBufferDetaching(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"ArrayBufferDetaching".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedArrayBufferDetachingProtector);
        PropertyCell::InvalidateProtector(
            Factory::array_buffer_detaching_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateArrayBufferMutable(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"ArrayBufferMutable".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedArrayBufferMutableProtector);
        PropertyCell::InvalidateProtector(
            Factory::array_buffer_mutable_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateArrayIteratorLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"ArrayIteratorLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedArrayIteratorLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::array_iterator_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateArraySpeciesLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"ArraySpeciesLookupChain".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedArraySpeciesLookupChainProtector);
        PropertyCell::InvalidateProtector(
            Factory::array_species_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateIsConcatSpreadableLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"IsConcatSpreadableLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedIsConcatSpreadableLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::is_concat_spreadable_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateMapIteratorLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"MapIteratorLookupChain".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedMapIteratorLookupChainProtector);
        PropertyCell::InvalidateProtector(
            Factory::map_iterator_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateMegaDOM(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"MegaDOM".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedMegaDOMProtector);
        PropertyCell::InvalidateProtector(
            Factory::mega_dom_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateNoDateTimeConfigurationChange(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"NoDateTimeConfigurationChange".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedNoDateTimeConfigurationChangeProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::no_date_time_configuration_change_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateNoElements(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"NoElements".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedNoElementsProtector);
        PropertyCell::InvalidateProtector(
            Factory::no_elements_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateNoProfiling(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"NoProfiling".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedNoProfilingProtector);
        PropertyCell::InvalidateProtector(
            Factory::no_profiling_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateNoUndetectableObjects(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"NoUndetectableObjects".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedNoUndetectableObjectsProtector);
        PropertyCell::InvalidateProtector(
            Factory::no_undetectable_objects_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateNumberStringNotRegexpLike(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"NumberStringNotRegexpLike".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedNumberStringNotRegexpLikeProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::number_string_not_regexp_like_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidatePromiseHook(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"PromiseHook".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedPromiseHookProtector);
        PropertyCell::InvalidateProtector(
            Factory::promise_hook_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidatePromiseResolveLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"PromiseResolveLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedPromiseResolveLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::promise_resolve_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidatePromiseSpeciesLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"PromiseSpeciesLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedPromiseSpeciesLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::promise_species_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidatePromiseThenLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"PromiseThenLookupChain".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedPromiseThenLookupChainProtector);
        PropertyCell::InvalidateProtector(
            Factory::promise_then_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateRegExpSpeciesLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"RegExpSpeciesLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedRegExpSpeciesLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::regexp_species_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateSetIteratorLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"SetIteratorLookupChain".as_ptr());
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kInvalidatedSetIteratorLookupChainProtector);
        PropertyCell::InvalidateProtector(
            Factory::set_iterator_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateStringIteratorLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"StringIteratorLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedStringIteratorLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::string_iterator_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateStringLengthOverflowLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"StringLengthOverflowLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedStringLengthOverflowLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::string_length_protector(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateStringWrapperToPrimitive(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"StringWrapperToPrimitive".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedStringWrapperToPrimitiveProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::string_wrapper_to_primitive_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }

    pub unsafe fn InvalidateTypedArraySpeciesLookupChain(isolate: *mut Isolate) {
        if (*v8_flags.p()).trace_protector_invalidation.to_bool() {
            TraceProtectorInvalidation(c"TypedArraySpeciesLookupChain".as_ptr());
        }
        Isolate::CountUsage(
            isolate,
            crate::include::v8_isolate::Isolate::kInvalidatedTypedArraySpeciesLookupChainProtector,
        );
        PropertyCell::InvalidateProtector(
            Factory::typed_array_species_protector(Isolate::factory(isolate))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            isolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protectors {
    pub _empty: u8,
}

impl Protectors {
    pub const kProtectorValid: i32 = 1;

    pub const kProtectorInvalid: i32 = 0;
}
