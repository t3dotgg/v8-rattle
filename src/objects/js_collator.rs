// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collator-inl.h, src/objects/js-collator.cc, src/objects/js-collator.h

use crate::imports::{
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, getAvailableLocales, getBaseName,
    icu_78_createInstance_Locale_ref_UErrorCode_ref_d99af, icu_78_ctor_Locale_ref_4c688, icu_78_ctor_i8_ptr_0e3bd,
    icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3, setUnicodeKeywordValue, strcmp,
};
use crate::include::v8_maybe::{
    Just_ShouldThrow_148, Maybe_CaseFirst, Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_Sensitivity, Maybe_Usage,
    Maybe_bool, Maybe_string, Maybe_vector_string, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::less_string;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_Collator;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::set::set_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration_vtable;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::uloc::ULOC_VALID_LOCALE;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, Collator_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::ucol::{
    UCOL_ALTERNATE_HANDLING, UCOL_CASE_FIRST, UCOL_CASE_LEVEL, UCOL_LOWER_FIRST, UCOL_NON_IGNORABLE,
    UCOL_NORMALIZATION_MODE, UCOL_NUMERIC_COLLATION, UCOL_OFF, UCOL_ON, UCOL_PRIMARY, UCOL_QUATERNARY, UCOL_SECONDARY,
    UCOL_SHIFTED, UCOL_STRENGTH, UCOL_TERTIARY, UCOL_UPPER_FIRST, UColAttributeValue,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::LazyInstanceImpl_1469;
use crate::src::copies::lib::__memory::unique_ptr::{
    op_eq_Collator_default_delete_Collator, unique_ptr_Collator, unique_ptr_StringEnumeration,
};
use crate::src::copies::lib::__optional::optional::{optional_CaseFirst, optional_Sensitivity, optional_Usage};
use crate::src::copies::lib::array::{
    array_CaseFirst_3, array_Sensitivity_4, array_Usage_2, to_array_const_string_view_2, to_array_const_string_view_3,
    to_array_const_string_view_4,
};
use crate::src::copies::lib::map::{op_eq___map_iterator_5ad6_ref, op_ne___map_iterator_5ad6_ref};
use crate::src::copies::lib::span::{
    span_const_CaseFirst, span_const_Sensitivity, span_const_Usage, span_const_string_view,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSCollator, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, Handle_JSCollator,
};
use crate::src::handles::maybe_handles::MaybeHandle_JSCollator;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_JSCollator_JSObject_Handle, Cast_Managed_Collator_Foreign_Tagged};
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale};
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed_Collator, Managed_Collator_Ptr};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetBoolOption, GetStringOption, GetStringOption_CaseFirst, GetStringOption_Sensitivity,
    GetStringOption_Usage,
};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_Foreign, Tagged_Managed_Collator, Tagged_Object, Tagged_String_, Tagged_Union_Undefined_JSFunction,
};
use crate::src::objects::tagged_field::{
    TaggedMember_Foreign, TaggedMember_String_, TaggedMember_Union_Undefined_JSFunction,
};

impl JSCollator {
    #[inline]
    pub unsafe fn icu_collator(this: *const Self) -> Tagged_Managed_Collator {
        Cast_Managed_Collator_Foreign_Tagged((*this).icu_collator_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_collator(this: *mut Self, value: Tagged_Managed_Collator, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(
            &raw mut (*this).icu_collator_,
            &raw mut (*this).base.base.base,
            Tagged_Foreign::new_Managed_Collator(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_compare(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_compare_.load()
    }

    #[inline]
    pub unsafe fn set_bound_compare(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::store(
            &raw mut (*this).bound_compare_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
    }
}

pub type Usage = i32;
pub mod usage {
    pub const SORT: i32 = 0;
    pub const SEARCH: i32 = 1;
}

pub type Sensitivity = i32;
pub mod sensitivity {
    pub const kBase: i32 = 0;
    pub const kAccent: i32 = 1;
    pub const kCase: i32 = 2;
    pub const kVariant: i32 = 3;
    pub const kUndefined: i32 = 4;
}

// enum for "caseFirst" option.
pub type CaseFirst = i32;
pub mod case_first {
    pub const kUndefined: i32 = 0;
    pub const kUpper: i32 = 1;
    pub const kLower: i32 = 2;
    pub const kFalse: i32 = 3;
}

pub unsafe fn GetCaseFirst(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    method_name: *const i8,
) -> Maybe_CaseFirst {
    GetStringOption_CaseFirst(
        isolate,
        options,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::caseFirst_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        method_name,
        span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
            string_view { __data_: c"upper".as_ptr(), __size_: 5 },
            string_view { __data_: c"lower".as_ptr(), __size_: 5 },
            string_view { __data_: c"false".as_ptr(), __size_: 5 },
        ])),
        span_const_CaseFirst::new_CaseFirst_3(&array_CaseFirst_3 {
            __elems_: [case_first::kUpper, case_first::kLower, case_first::kFalse],
        }),
        optional_CaseFirst::new_CaseFirst_0(case_first::kUndefined),
    )
}

// TODO(gsathya): Consider internalizing the value strings.
pub unsafe fn CreateDataPropertyForOptions_i8_ptr(
    isolate: *mut Isolate,
    options: DirectHandle_JSObject,
    key: DirectHandle_String_,
    value: *const i8,
) {
    let value_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        value,
        allocation_type::kYoung,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    let maybe = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
        DirectHandle_Name::new_String__DirectHandle_String_(key),
        DirectHandle_Object::new_String__DirectHandle_String_(value_str),
        Just_ShouldThrow_148(kDontThrow),
    );
}

pub unsafe fn CreateDataPropertyForOptions(
    isolate: *mut Isolate,
    options: DirectHandle_JSObject,
    key: DirectHandle_String_,
    value: bool,
) {
    let value_obj = DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        value,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    let maybe = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
        DirectHandle_Name::new_String__DirectHandle_String_(key),
        value_obj,
        Just_ShouldThrow_148(kDontThrow),
    );
}

impl JSCollator {
    // static
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, collator: DirectHandle_JSCollator) -> DirectHandle_JSObject {
        let options = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut icu_collator =
            Managed_Collator::ptr(Self::icu_collator(collator.op_arrow().op_arrow().op_arrow()).op_arrow());
        let _icu_collator = rt::guard(&raw mut icu_collator);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let this_1 = Managed_Collator_Ptr::op_arrow(&raw mut icu_collator) as *const Collator;
        let numeric: bool = ((**(this_1 as *const *const Collator_vtable)).getAttribute)(
            this_1,
            UCOL_NUMERIC_COLLATION,
            &raw mut status,
        ) == UCOL_ON;
        let mut case_first: *const i8 = std::ptr::null::<i8>();
        status = U_ZERO_ERROR;
        let this_2 = Managed_Collator_Ptr::op_arrow(&raw mut icu_collator) as *const Collator;
        match ((**(this_2 as *const *const Collator_vtable)).getAttribute)(this_2, UCOL_CASE_FIRST, &raw mut status) {
            UCOL_LOWER_FIRST => {
                case_first = c"lower".as_ptr();
            }
            UCOL_UPPER_FIRST => {
                case_first = c"upper".as_ptr();
            }
            _ => {
                case_first = c"false".as_ptr();
            }
        }
        let mut sensitivity: *const i8 = std::ptr::null::<i8>();
        status = U_ZERO_ERROR;
        let this_3 = Managed_Collator_Ptr::op_arrow(&raw mut icu_collator) as *const Collator;
        match ((**(this_3 as *const *const Collator_vtable)).getAttribute)(this_3, UCOL_STRENGTH, &raw mut status) {
            UCOL_PRIMARY => {
                status = U_ZERO_ERROR;
                // case level: true + s1 -> case, s1 -> base.
                let this_4 = Managed_Collator_Ptr::op_arrow(&raw mut icu_collator) as *const Collator;
                if UCOL_ON
                    == ((**(this_4 as *const *const Collator_vtable)).getAttribute)(
                        this_4,
                        UCOL_CASE_LEVEL,
                        &raw mut status,
                    )
                {
                    sensitivity = c"case".as_ptr();
                } else {
                    sensitivity = c"base".as_ptr();
                }
            }
            UCOL_SECONDARY => {
                sensitivity = c"accent".as_ptr();
            }
            UCOL_TERTIARY => {
                sensitivity = c"variant".as_ptr();
            }
            UCOL_QUATERNARY => {
                // We shouldn't get quaternary and identical from ICU, but if we do
                // put them into variant.
                sensitivity = c"variant".as_ptr();
            }
            _ => {
                sensitivity = c"variant".as_ptr();
            }
        }
        status = U_ZERO_ERROR;
        let this_5 = Managed_Collator_Ptr::op_arrow(&raw mut icu_collator) as *const Collator;
        let ignore_punctuation: bool = ((**(this_5 as *const *const Collator_vtable)).getAttribute)(
            this_5,
            UCOL_ALTERNATE_HANDLING,
            &raw mut status,
        ) == UCOL_SHIFTED;
        status = U_ZERO_ERROR;
        rt::large!(icu_locale, Locale);
        let this_6 = Managed_Collator_Ptr::op_arrow(&raw mut icu_collator) as *const Collator;
        ((**(this_6 as *const *const Collator_vtable)).getLocale)(
            icu_locale,
            this_6,
            ULOC_VALID_LOCALE,
            &raw mut status,
        );
        let _icu_locale = rt::guard(icu_locale);
        let mut collation: *const i8 = c"default".as_ptr();
        let mut usage: *const i8 = c"sort".as_ptr();
        let collation_key: *const i8 = c"co".as_ptr();
        status = U_ZERO_ERROR;
        let mut collation_value = rt::room!(string);
        Locale::getUnicodeKeywordValue_string(
            &raw mut collation_value,
            icu_locale,
            {
                let mut v_7 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_7, collation_key);
                v_7
            },
            &raw mut status,
        );
        let _collation_value = rt::guard(&raw mut collation_value);
        let mut locale = rt::room!(string);
        string::ctor(&raw mut locale);
        let _locale = rt::guard(&raw mut locale);
        if U_SUCCESS(status) != 0 {
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const collation_value, c"search".as_ptr()) {
                usage = c"search".as_ptr();
                // Search is disallowed as a collation value per spec. Let's
                // use `default`, instead.
                //
                // https://tc39.es/ecma402/#sec-properties-of-intl-collator-instances
                collation = c"default".as_ptr();
                // We clone the icu::Locale because we don't want the
                // icu_collator to be affected when we remove the collation key
                // below.
                rt::large!(new_icu_locale, Locale);
                icu_78_ctor_Locale_ref_4c688(new_icu_locale, icu_locale);
                let _new_icu_locale = rt::guard(new_icu_locale);
                // The spec forbids the search as a collation value in the
                // locale tag, so let's filter it out.
                status = U_ZERO_ERROR;
                setUnicodeKeywordValue(
                    new_icu_locale,
                    {
                        let mut v_8 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_8, collation_key);
                        v_8
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
                {
                    rt::temp!(t_10, Maybe_string);
                    rt::temp!(t_9, string);
                    Maybe_string::FromJust(t_9.p(), {
                        Intl::ToLanguageTag(t_10.p(), new_icu_locale);
                        t_10.live()
                    });
                    string::__Cr_op_assign_string_ref_7549b(&raw mut locale, t_9.live())
                };
            } else {
                collation = string::c_str(&raw const collation_value);
                {
                    rt::temp!(t_12, Maybe_string);
                    rt::temp!(t_11, string);
                    Maybe_string::FromJust(t_11.p(), {
                        Intl::ToLanguageTag(t_12.p(), icu_locale);
                        t_12.live()
                    });
                    string::__Cr_op_assign_string_ref_7549b(&raw mut locale, t_11.live())
                };
            }
        } else {
            // Find the default collator of the locale
            status = U_ZERO_ERROR;
            let mut enumeration = unique_ptr_StringEnumeration::new_65b6(
                icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3(
                    c"collation".as_ptr(),
                    icu_locale,
                    true as i8,
                    &raw mut status,
                ),
            );
            let _enumeration = rt::guard(&raw mut enumeration);
            if U_SUCCESS(status) != 0 {
                let this_13 = enumeration.op_arrow();
                let item: *const i8 = ((**(this_13 as *const *const StringEnumeration_vtable)).next)(
                    this_13,
                    std::ptr::null_mut::<i32>(),
                    &raw mut status,
                );
                if U_SUCCESS(status) != 0 && strcmp(item, c"standard".as_ptr()) != 0 {
                    string::op_assign_i8_ptr(&raw mut collation_value, item);
                    collation = string::c_str(&raw const collation_value);
                }
            }
            {
                rt::temp!(t_15, Maybe_string);
                rt::temp!(t_14, string);
                Maybe_string::FromJust(t_14.p(), {
                    Intl::ToLanguageTag(t_15.p(), icu_locale);
                    t_15.live()
                });
                string::__Cr_op_assign_string_ref_7549b(&raw mut locale, t_14.live())
            };
        }
        // If the collator return the locale differ from what got requested, we stored
        // it in the collator->locale. Otherwise, we just use the one from the
        // collator.
        if String_::length(Self::locale(collator.op_arrow().op_arrow().op_arrow()).op_arrow()) != 0 {
            // Get the locale from collator->locale() since we know in some cases
            // collator won't be able to return the requested one, such as zh_CN.
            let locale_from_collator = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Self::locale(collator.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let maybe = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(locale_from_collator),
                Just_ShouldThrow_148(kDontThrow),
            );
        } else {
            // Just return from the collator for most of the cases that we can recover
            // from the collator.
            CreateDataPropertyForOptions_i8_ptr(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::locale_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                string::c_str(&raw const locale),
            );
        }
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::usage_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            usage,
        );
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::sensitivity_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            sensitivity,
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::ignorePunctuation_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            ignore_punctuation,
        );
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::collation_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            collation,
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            numeric,
        );
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::caseFirst_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            case_first,
        );
        options
    }
}

pub unsafe fn ToCaseFirst(str_: *const i8) -> CaseFirst {
    if strcmp(str_, c"upper".as_ptr()) == 0 {
        return case_first::kUpper;
    }
    if strcmp(str_, c"lower".as_ptr()) == 0 {
        return case_first::kLower;
    }
    if strcmp(str_, c"false".as_ptr()) == 0 {
        return case_first::kFalse;
    }
    case_first::kUndefined
}

pub unsafe fn ToUColAttributeValue(case_first: CaseFirst) -> UColAttributeValue {
    match case_first {
        case_first::kUpper => return UCOL_UPPER_FIRST,
        case_first::kLower => return UCOL_LOWER_FIRST,
        case_first::kFalse | case_first::kUndefined => return UCOL_OFF,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn SetNumericOption(icu_collator: *mut Collator, numeric: bool) {
    let mut status: UErrorCode = U_ZERO_ERROR;
    ((**(icu_collator as *const *const Collator_vtable)).setAttribute)(
        icu_collator,
        UCOL_NUMERIC_COLLATION,
        if numeric { UCOL_ON } else { UCOL_OFF },
        &raw mut status,
    );
}

pub unsafe fn SetCaseFirstOption(icu_collator: *mut Collator, case_first: CaseFirst) {
    let mut status: UErrorCode = U_ZERO_ERROR;
    ((**(icu_collator as *const *const Collator_vtable)).setAttribute)(
        icu_collator,
        UCOL_CASE_FIRST,
        ToUColAttributeValue(case_first),
        &raw mut status,
    );
}

impl JSCollator {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        options_obj: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeHandle_JSCollator {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeHandle_JSCollator::new_JSCollator(Handle_JSCollator::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !CoerceOptionsToObject(isolate, options_obj, service).To_JSReceiver(&raw mut options) {
            return MaybeHandle_JSCollator::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let usage be ? GetOption(options, "usage", "string", « "sort",
        // "search" », "sort").
        let maybe_usage = GetStringOption_Usage(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::usage_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"sort".as_ptr(), __size_: 4 },
                string_view { __data_: c"search".as_ptr(), __size_: 6 },
            ])),
            span_const_Usage::new_Usage_2(&array_Usage_2 { __elems_: [usage::SORT, usage::SEARCH] }),
            optional_Usage::new_Usage_0(usage::SORT),
        );
        if maybe_usage.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        let usage = Maybe_Usage::FromJust(&raw const maybe_usage);
        // 9. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 10. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        // x. Let _collation_ be ? GetOption(_options_, *"collation"*, *"string"*,
        // *undefined*, *undefined*).
        let mut collation_str = DirectHandle_String_::new();
        let maybe_collation = GetStringOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::collation_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            &raw mut collation_str,
        );
        if maybe_collation.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        // Unfortunately needs to be a std::string because of Intl::IsValidCollation
        let mut collation_stdstr = rt::room!(string);
        string::ctor(&raw mut collation_stdstr);
        let _collation_stdstr = rt::guard(&raw mut collation_stdstr);
        // x. If _collation_ is not *undefined*, then
        if Maybe_bool::FromJust_const(&raw const maybe_collation) {
            {
                rt::temp!(t_1, string);
                String_::ToStdString(t_1.p(), collation_str.op_arrow().op_arrow().op_arrow());
                string::__Cr_op_assign_string_ref_7549b(&raw mut collation_stdstr, t_1.live())
            };
            // 1. If _collation_ does not match the Unicode Locale Identifier `type`
            // nonterminal, throw a *RangeError* exception.
            if !JSLocale::Is38AlphaNumList(string::to_string_view(&raw const collation_stdstr)) {
                let isolate__ = isolate;
                Isolate::Throw(isolate__, Tagged_Object::new_TaggedImpl_1_usize(Factory::NewRangeError_b341(Isolate::factory(isolate__), message_template::kInvalid, FactoryBase_Factory::collation_string(Isolate::factory(isolate) as *mut FactoryBase_Factory), collation_str).op_deref().base.base), std::ptr::null_mut::<MessageLocation>(), false);
                return MaybeHandle_JSCollator::new_NullMaybeType(kNullMaybe);
            }
        }
        // 11. Let numeric be ? GetOption(options, "numeric", "boolean",
        // undefined, undefined).
        // 12. If numeric is not undefined, then
        //    a. Let numeric be ! ToString(numeric).
        //
        // Note: We omit the ToString(numeric) operation as it's not
        // observable. GetBoolOption returns a Boolean and
        // ToString(Boolean) is not side-effecting.
        //
        // 13. Set opt.[[kn]] to numeric.
        let mut numeric = false;
        let found_numeric = GetBoolOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            &raw mut numeric,
        );
        if found_numeric.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        // 14. Let caseFirst be ? GetOption(options, "caseFirst", "string",
        //     « "upper", "lower", "false" », undefined).
        let maybe_case_first = GetCaseFirst(isolate, options, service);
        if maybe_case_first.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        let case_first = Maybe_CaseFirst::FromJust(&raw const maybe_case_first);
        // 17. Let r be ResolveLocale(%Collator%.[[AvailableLocales]],
        // requestedLocales, opt, %Collator%.[[RelevantExtensionKeys]],
        // localeData).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_4, [string; 3]);
            rt::temp!(t_3, set_string);
            rt::large_temp!(t_2, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_2.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_3.p(),
                        initializer_list_string {
                            __begin_: {
                                let a_5 = t_4.p() as *mut string;
                                string::ctor_0(a_5, c"co".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_5.add(1), c"kn".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_5.add(2), c"kf".as_ptr(), rt::zeroed!(allocator_i8));
                                t_4.live()
                            } as *const string,
                            __size_: 3,
                        },
                        rt::zeroed!(less_string),
                    );
                    t_3.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_2.live(), r)
        } {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_JSCollator::new_NullMaybeType(kNullMaybe);
        }
        // 18. Set collator.[[Locale]] to r.[[locale]].
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        // 19. Let collation be r.[[co]].
        let mut status: UErrorCode = U_ZERO_ERROR;
        if Maybe_bool::FromJust_const(&raw const maybe_collation) {
            let co_extension_it = map_string_string::find_i8_array_less_string_0(
                &raw mut (*r).extensions,
                c"co".as_ptr() as *const [i8; 3],
            );
            if op_ne___map_iterator_5ad6_ref(
                co_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const co_extension_it)).second,
                &raw const collation_stdstr,
            ) && Intl::IsValidCollation(icu_locale, &raw const collation_stdstr)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_6 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_6, c"co".as_ptr());
                        v_6
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        }
        // 5. Set collator.[[Usage]] to usage.
        //
        // 6. If usage is "sort", then
        //    a. Let localeData be %Collator%.[[SortLocaleData]].
        // 7. Else,
        //    a. Let localeData be %Collator%.[[SearchLocaleData]].
        //
        // The Intl spec doesn't allow us to use "search" as an extension
        // value for collation as per:
        // https://tc39.es/ecma402/#sec-intl-collator-internal-slots
        //
        // But the only way to pass the value "search" for collation from
        // the options object to ICU is to use the 'co' extension keyword.
        //
        // This will need to be filtered out when creating the
        // resolvedOptions object.
        rt::large!(data_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(data_locale, icu_locale);
        let _data_locale = rt::guard(data_locale);
        if usage == usage::SEARCH {
            let mut set_status: UErrorCode = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                data_locale,
                {
                    let mut v_7 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_7, c"co".as_ptr());
                    v_7
                },
                {
                    let mut v_8 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_8, c"search".as_ptr());
                    v_8
                },
                &raw mut set_status,
            );
        } else if Maybe_bool::FromJust_const(&raw const maybe_collation)
            && Intl::IsValidCollation(icu_locale, &raw const collation_stdstr)
        {
            setUnicodeKeywordValue(
                data_locale,
                {
                    let mut v_9 = rt::room!(StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(&raw mut v_9, c"co".as_ptr());
                    v_9
                },
                StringPiece::new_string_ref(&raw const collation_stdstr),
                &raw mut status,
            );
            if op_eq___map_iterator_5ad6_ref(
                map_string_string::find_i8_array_less_string_0(
                    &raw mut (*r).extensions,
                    c"co".as_ptr() as *const [i8; 3],
                ),
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_10 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_10, c"co".as_ptr());
                        v_10
                    },
                    StringPiece::new_string_ref(&raw const collation_stdstr),
                    &raw mut status,
                );
            }
        }
        let mut icu_collator = unique_ptr_Collator::new_default_delete_Collator_0(
            icu_78_createInstance_Locale_ref_UErrorCode_ref_d99af(data_locale, &raw mut status),
        );
        let _icu_collator = rt::guard(&raw mut icu_collator);
        if U_FAILURE(status) != 0
            || op_eq_Collator_default_delete_Collator(icu_collator, std::ptr::null_mut::<rt::c_void>())
        {
            status = U_ZERO_ERROR;
            // Remove extensions and try again.
            rt::large!(no_extension_locale, Locale);
            ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                no_extension_locale,
                getBaseName(data_locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            let _no_extension_locale = rt::guard(no_extension_locale);
            unique_ptr_Collator::reset(
                &raw mut icu_collator,
                icu_78_createInstance_Locale_ref_UErrorCode_ref_d99af(no_extension_locale, &raw mut status),
            );
            if U_FAILURE(status) != 0
                || op_eq_Collator_default_delete_Collator(icu_collator, std::ptr::null_mut::<rt::c_void>())
            {
                let isolate___3 = isolate;
                Isolate::Throw(
                    isolate___3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kIcuError)
                            .op_deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle_JSCollator::new_NullMaybeType(kNullMaybe);
            }
        }
        rt::large!(collator_locale, Locale);
        let this_11 = icu_collator.op_arrow() as *const Collator;
        ((**(this_11 as *const *const Collator_vtable)).getLocale)(
            collator_locale,
            this_11,
            ULOC_VALID_LOCALE,
            &raw mut status,
        );
        let _collator_locale = rt::guard(collator_locale);
        // 22. If relevantExtensionKeys contains "kn", then
        //     a. Set collator.[[Numeric]] to ! SameValue(r.[[kn]], "true").
        //
        // If the numeric value is passed in through the options object,
        // then we use it. Otherwise, we check if the numeric value is
        // passed in through the unicode extensions.
        status = U_ZERO_ERROR;
        let kn_extension_it =
            map_string_string::find_i8_array_less_string_0(&raw mut (*r).extensions, c"kn".as_ptr() as *const [i8; 3]);
        if Maybe_bool::FromJust_const(&raw const found_numeric) {
            SetNumericOption(icu_collator.get(), numeric);
            if op_ne___map_iterator_5ad6_ref(
                kn_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) && op_eq_i8_char_traits_i8_allocator_i8(
                &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const kn_extension_it)).second,
                c"false".as_ptr(),
            ) == numeric
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_12 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_12, c"kn".as_ptr());
                        v_12
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        } else if op_ne___map_iterator_5ad6_ref(
            kn_extension_it,
            map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
        ) {
            SetNumericOption(
                icu_collator.get(),
                op_eq_i8_char_traits_i8_allocator_i8(
                    &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const kn_extension_it)).second,
                    c"true".as_ptr(),
                ),
            );
        }
        // 23. If relevantExtensionKeys contains "kf", then
        //     a. Set collator.[[CaseFirst]] to r.[[kf]].
        //
        // If the caseFirst value is passed in through the options object,
        // then we use it. Otherwise, we check if the caseFirst value is
        // passed in through the unicode extensions.
        let kf_extension_it =
            map_string_string::find_i8_array_less_string_0(&raw mut (*r).extensions, c"kf".as_ptr() as *const [i8; 3]);
        if case_first != case_first::kUndefined {
            SetCaseFirstOption(icu_collator.get(), case_first);
            if op_ne___map_iterator_5ad6_ref(
                kf_extension_it,
                map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
            ) && case_first
                != ToCaseFirst(string::c_str(
                    &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const kf_extension_it)).second,
                ))
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        let mut v_13 = rt::room!(StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(&raw mut v_13, c"kf".as_ptr());
                        v_13
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        } else if op_ne___map_iterator_5ad6_ref(
            kf_extension_it,
            map_string_string::__Cr_end_b1892(&raw mut (*r).extensions),
        ) {
            SetCaseFirstOption(
                icu_collator.get(),
                ToCaseFirst(string::c_str(
                    &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aad06(&raw const kf_extension_it)).second,
                )),
            );
        }
        // Normalization is always on, by the spec. We are free to optimize
        // if the strings are already normalized (but we don't have a way to tell
        // that right now).
        status = U_ZERO_ERROR;
        let this_14 = icu_collator.op_arrow();
        ((**(this_14 as *const *const Collator_vtable)).setAttribute)(
            this_14,
            UCOL_NORMALIZATION_MODE,
            UCOL_ON,
            &raw mut status,
        );
        // 24. Let sensitivity be ? GetOption(options, "sensitivity",
        // "string", « "base", "accent", "case", "variant" », undefined).
        let maybe_sensitivity = GetStringOption_Sensitivity(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::sensitivity_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            service,
            span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
                string_view { __data_: c"base".as_ptr(), __size_: 4 },
                string_view { __data_: c"accent".as_ptr(), __size_: 6 },
                string_view { __data_: c"case".as_ptr(), __size_: 4 },
                string_view { __data_: c"variant".as_ptr(), __size_: 7 },
            ])),
            span_const_Sensitivity::new_Sensitivity_4(&array_Sensitivity_4 {
                __elems_: [sensitivity::kBase, sensitivity::kAccent, sensitivity::kCase, sensitivity::kVariant],
            }),
            optional_Sensitivity::new_Sensitivity_0(sensitivity::kUndefined),
        );
        if maybe_sensitivity.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        let mut sensitivity = Maybe_Sensitivity::FromJust(&raw const maybe_sensitivity);
        // 25. If sensitivity is undefined, then
        if sensitivity == sensitivity::kUndefined {
            // 25. a. If usage is "sort", then
            if usage == usage::SORT {
                // 25. a. i. Let sensitivity be "variant".
                sensitivity = sensitivity::kVariant;
            }
        }
        // 26. Set collator.[[Sensitivity]] to sensitivity.
        match sensitivity {
            sensitivity::kBase => {
                let this_15 = icu_collator.op_arrow();
                ((**(this_15 as *const *const Collator_vtable)).setStrength)(this_15, Collator::PRIMARY);
            }
            sensitivity::kAccent => {
                let this_16 = icu_collator.op_arrow();
                ((**(this_16 as *const *const Collator_vtable)).setStrength)(this_16, Collator::SECONDARY);
            }
            sensitivity::kCase => {
                let this_17 = icu_collator.op_arrow();
                ((**(this_17 as *const *const Collator_vtable)).setStrength)(this_17, Collator::PRIMARY);
                status = U_ZERO_ERROR;
                let this_18 = icu_collator.op_arrow();
                ((**(this_18 as *const *const Collator_vtable)).setAttribute)(
                    this_18,
                    UCOL_CASE_LEVEL,
                    UCOL_ON,
                    &raw mut status,
                );
            }
            sensitivity::kVariant => {
                let this_19 = icu_collator.op_arrow();
                ((**(this_19 as *const *const Collator_vtable)).setStrength)(this_19, Collator::TERTIARY);
            }
            sensitivity::kUndefined => {}
            _ => {}
        }
        // 27.Let ignorePunctuation be ? GetOption(options,
        // "ignorePunctuation", "boolean", undefined, false).
        let mut ignore_punctuation: bool = false;
        let found_ignore_punctuation = GetBoolOption(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::ignorePunctuation_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            &raw mut ignore_punctuation,
        );
        if found_ignore_punctuation.IsEmpty() {
            return MaybeHandle_JSCollator::new();
        }
        // Note: The following implementation does not strictly follow the spec text
        // due to https://github.com/tc39/ecma402/issues/832
        // If the ignorePunctuation is not defined, instead of fall back
        // to default false, we just depend on ICU to default based on the
        // built in locale collation rule, which in "th" locale that is true
        // but false on other locales.
        if Maybe_bool::FromJust_const(&raw const found_ignore_punctuation) {
            status = U_ZERO_ERROR;
            let this_20 = icu_collator.op_arrow();
            ((**(this_20 as *const *const Collator_vtable)).setAttribute)(
                this_20,
                UCOL_ALTERNATE_HANDLING,
                if ignore_punctuation { UCOL_SHIFTED } else { UCOL_NON_IGNORABLE },
                &raw mut status,
            );
        }
        let managed_collator = Managed_Collator::From(
            isolate,
            0,
            shared_ptr_Collator::new_Collator_d3ae(&raw mut icu_collator),
            allocation_type::kYoung,
        );
        let mut maybe_locale_str = rt::room!(Maybe_string);
        Intl::ToLanguageTag(&raw mut maybe_locale_str, icu_locale);
        let _maybe_locale_str = rt::guard(&raw mut maybe_locale_str);
        if Maybe_string::IsEmpty(&raw const maybe_locale_str) {
            return MaybeHandle_JSCollator::new();
        }
        let locale_str: DirectHandle_String_ = {
            rt::temp!(t_21, string);
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string::c_str({
                    Maybe_string::FromJust_const(t_21.p(), &raw const maybe_locale_str);
                    t_21.live()
                }),
                allocation_type::kYoung,
            ))
        };
        // Now all properties are ready, so we can allocate the result object.
        let collator = Cast_JSCollator_JSObject_Handle(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_icu_collator(collator.op_arrow().op_arrow(), managed_collator.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_locale(collator.op_arrow().op_arrow(), locale_str.op_deref(), UPDATE_WRITE_BARRIER);
        // 29. Return collator.
        MaybeHandle_JSCollator::new_JSCollator(collator)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollatorAvailableLocales_vtable {
    pub destroy: unsafe fn(*mut CollatorAvailableLocales),
    pub delete: unsafe fn(*mut CollatorAvailableLocales),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollatorAvailableLocales {
    pub vptr: *const rt::Table,
    pub set_: set_string,
}

pub static CollatorAvailableLocales_VTABLE: rt::Const<(rt::VTable<CollatorAvailableLocales_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollatorAvailableLocales_vtable {
            destroy: CollatorAvailableLocales::dtor,
            delete: |p0| unsafe {
                CollatorAvailableLocales::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CollatorAvailableLocales {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const CollatorAvailableLocales_VTABLE.0.0.slots as *const rt::Table;
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut num_locales: i32 = 0;
        let icu_available_locales = getAvailableLocales(&raw mut num_locales);
        let mut locales = vector_string::__Cr_new_5aa64();
        let _locales = rt::guard(&raw mut locales);
        vector_string::__Cr_reserve_usize_5c159(&raw mut locales, num_locales as usize);
        let mut i: i32 = 0;
        while i < num_locales {
            {
                rt::temp!(t_2, Maybe_string);
                rt::temp!(t_1, string);
                Maybe_string::FromJust(t_1.p(), {
                    Intl::ToLanguageTag(t_2.p(), icu_available_locales.offset(i as isize));
                    t_2.live()
                });
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut locales, t_1.live());
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_3, set_string);
            Intl::BuildLocaleSet(t_3.p(), &raw const locales, c"icudt78l-coll".as_ptr(), std::ptr::null::<i8>());
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_3.live())
        };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const CollatorAvailableLocales_VTABLE.0.0.slots as *const rt::Table;
        set_string::__Cr_dtor_33749(&raw mut (*this).set_);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl JSCollator {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        CollatorAvailableLocales::Get(LazyInstanceImpl_1469::Pointer(
            JSCollator_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSCollator_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_1469> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollator {
    pub base: JSObject,
    pub icu_collator_: TaggedMember_Foreign,
    pub bound_compare_: TaggedMember_Union_Undefined_JSFunction,
    pub locale_: TaggedMember_String_,
}

impl JSCollator {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
