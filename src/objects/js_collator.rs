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
use crate::include::v8_internal::kIcuCollatorTag;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, op_eq, unique_ptr_Collator, unique_ptr_StringEnumeration,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_af2b};
use crate::lib::__utility::pair::pair_const_string_const_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_string_string};
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::{
    basic_string, op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration_vtable;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::uloc::ULOC_VALID_LOCALE;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, Collator_vtable};
use crate::lib::third_party::icu::source::i18n::unicode::ucol::{
    UCOL_ALTERNATE_HANDLING, UCOL_CASE_FIRST, UCOL_CASE_LEVEL, UCOL_LOWER_FIRST, UCOL_NON_IGNORABLE,
    UCOL_NORMALIZATION_MODE, UCOL_NUMERIC_COLLATION, UCOL_OFF, UCOL_ON, UCOL_PRIMARY, UCOL_QUATERNARY, UCOL_SECONDARY,
    UCOL_SHIFTED, UCOL_STRENGTH, UCOL_TERTIARY, UCOL_UPPER_FIRST, UColAttributeValue,
};
use crate::opaque::__value_type_const_string_const_string;
use crate::src::base::lazy_instance::LazyInstanceImpl_1469;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::array::{
    to_array_const_string_view_2, to_array_const_string_view_3, to_array_const_string_view_4,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, Managed_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetBoolOption, GetStringOption, GetStringOption_span_const_string_view,
};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_Undefined_JSFunction, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMember_Union_Undefined_JSFunction};

impl JSCollator {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn icu_collator(this: *const Self) -> internal_Tagged_c3d49<Managed<Collator>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Foreign, Managed<Collator>>(
            (*this).icu_collator_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_collator(
        this: *mut Self,
        value: internal_Tagged_c3d49<Managed<Collator>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Foreign>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_collator_,
            &raw mut (*this).base.base.base,
            <internal_Tagged_c3d49<Foreign>>::internal_new_T_768_2b277::<Managed<Collator>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_compare(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_compare_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_compare(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_compare_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn locale(this: *const Self) -> internal_Tagged_c3d49<String_> {
        (*this).locale_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: internal_Tagged_c3d49<String_>, mode: WriteBarrierMode) {
        <TaggedMember<String_>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).locale_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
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

/// enum for "caseFirst" option.
pub type CaseFirst = i32;
pub mod case_first {
    pub const kUndefined: i32 = 0;
    pub const kUpper: i32 = 1;
    pub const kLower: i32 = 2;
    pub const kFalse: i32 = 3;
}

pub unsafe fn GetCaseFirst(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<i32> {
    GetStringOption_span_const_string_view(
        isolate,
        options,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_caseFirst_string_6d28e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"upper".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"lower".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"false".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ])),
        __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
            __elems_: [case_first::kUpper, case_first::kLower, case_first::kFalse],
        }),
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(case_first::kUndefined),
    )
}

/// TODO(gsathya): Consider internalizing the value strings.
pub unsafe fn CreateDataPropertyForOptions_i8_ptr(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    key: DirectHandle<String_>,
    value: *const i8,
) {
    let value_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        ),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
        DirectHandle::<Name>::new_T_669::<String_>(key),
        DirectHandle::<Object>::new_T_669::<String_>(value_str),
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
    );
}

pub unsafe fn CreateDataPropertyForOptions(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    key: DirectHandle<String_>,
    value: bool,
) {
    let value_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        ),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
        DirectHandle::<Name>::new_T_669::<String_>(key),
        value_obj,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
    );
}

impl JSCollator {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, collator: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut icu_collator = Managed::<Collator>::ptr::<{ kIcuCollatorTag }>(
            Self::icu_collator(collator.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _icu_collator = rt::guard(&raw mut icu_collator);
        let mut status = U_ZERO_ERROR;
        let this_1 = Managed_Ptr::<Collator>::op_arrow(&raw mut icu_collator) as *const Collator;
        let numeric = ((**(this_1 as *const *const Collator_vtable)).getAttribute)(
            this_1,
            UCOL_NUMERIC_COLLATION,
            &raw mut status,
        ) == UCOL_ON;
        status = U_ZERO_ERROR;
        let this_2 = Managed_Ptr::<Collator>::op_arrow(&raw mut icu_collator) as *const Collator;
        let case_first: *const i8 = match ((**(this_2 as *const *const Collator_vtable)).getAttribute)(
            this_2,
            UCOL_CASE_FIRST,
            &raw mut status,
        ) {
            UCOL_LOWER_FIRST => c"lower".as_ptr(),
            UCOL_UPPER_FIRST => c"upper".as_ptr(),
            _ => c"false".as_ptr(),
        };
        status = U_ZERO_ERROR;
        let this_3 = Managed_Ptr::<Collator>::op_arrow(&raw mut icu_collator) as *const Collator;
        let sensitivity: *const i8 = match ((**(this_3 as *const *const Collator_vtable)).getAttribute)(
            this_3,
            UCOL_STRENGTH,
            &raw mut status,
        ) {
            UCOL_PRIMARY => {
                status = U_ZERO_ERROR;
                // case level: true + s1 -> case, s1 -> base.
                let this_4 = Managed_Ptr::<Collator>::op_arrow(&raw mut icu_collator) as *const Collator;
                if UCOL_ON
                    == ((**(this_4 as *const *const Collator_vtable)).getAttribute)(
                        this_4,
                        UCOL_CASE_LEVEL,
                        &raw mut status,
                    )
                {
                    c"case".as_ptr()
                } else {
                    c"base".as_ptr()
                }
            }
            UCOL_SECONDARY => c"accent".as_ptr(),
            UCOL_TERTIARY => c"variant".as_ptr(),
            UCOL_QUATERNARY => {
                // We shouldn't get quaternary and identical from ICU, but if we do
                // put them into variant.
                c"variant".as_ptr()
            }
            _ => c"variant".as_ptr(),
        };
        status = U_ZERO_ERROR;
        let this_5 = Managed_Ptr::<Collator>::op_arrow(&raw mut icu_collator) as *const Collator;
        let ignore_punctuation = ((**(this_5 as *const *const Collator_vtable)).getAttribute)(
            this_5,
            UCOL_ALTERNATE_HANDLING,
            &raw mut status,
        ) == UCOL_SHIFTED;
        status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        let this_6 = Managed_Ptr::<Collator>::op_arrow(&raw mut icu_collator) as *const Collator;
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
        let mut collation_value = rt::room!(basic_string<i8>);
        Locale::getUnicodeKeywordValue_string(
            &raw mut collation_value,
            icu_locale,
            {
                rt::local!(v_7, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_7, collation_key);
                *v_7
            },
            &raw mut status,
        );
        let _collation_value = rt::guard(&raw mut collation_value);
        rt::local!(locale, basic_string<i8>);
        <basic_string<i8>>::ctor(locale);
        let _locale = rt::guard(locale);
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
                rt::local!(new_icu_locale, Locale);
                icu_78_ctor_Locale_ref_4c688(new_icu_locale, icu_locale);
                let _new_icu_locale = rt::guard(new_icu_locale);
                // The spec forbids the search as a collation value in the
                // locale tag, so let's filter it out.
                status = U_ZERO_ERROR;
                setUnicodeKeywordValue(
                    new_icu_locale,
                    {
                        rt::local!(v_8, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_8, collation_key);
                        *v_8
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
                {
                    rt::temp!(t_10, Maybe<basic_string<i8>>);
                    rt::temp!(t_9, basic_string<i8>);
                    Maybe::<basic_string<i8>>::v8_FromJust_7221e(t_9.p(), {
                        Intl::ToLanguageTag(t_10.p(), new_icu_locale);
                        t_10.live()
                    });
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(locale, t_9.live());
                }
            } else {
                collation = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const collation_value);
                {
                    rt::temp!(t_12, Maybe<basic_string<i8>>);
                    rt::temp!(t_11, basic_string<i8>);
                    Maybe::<basic_string<i8>>::v8_FromJust_7221e(t_11.p(), {
                        Intl::ToLanguageTag(t_12.p(), icu_locale);
                        t_12.live()
                    });
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(locale, t_11.live());
                }
            }
        } else {
            // Find the default collator of the locale
            status = U_ZERO_ERROR;
            let mut enumeration = unique_ptr_StringEnumeration::new_165(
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
                    <basic_string<i8>>::op_assign_i8_ptr(&raw mut collation_value, item);
                    collation = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const collation_value);
                }
            }
            {
                rt::temp!(t_15, Maybe<basic_string<i8>>);
                rt::temp!(t_14, basic_string<i8>);
                Maybe::<basic_string<i8>>::v8_FromJust_7221e(t_14.p(), {
                    Intl::ToLanguageTag(t_15.p(), icu_locale);
                    t_15.live()
                });
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(locale, t_14.live());
            }
        }
        // 5. For each row of Table 2, except the header row, in table order, do
        //    ...
        // Table 2: Resolved Options of Collator Instances
        //  Internal Slot            Property               Extension Key
        //    [[Locale]                "locale"
        //    [[Usage]                 "usage"
        //    [[Sensitivity]]          "sensitivity"
        //    [[IgnorePunctuation]]    "ignorePunctuation"
        //    [[Collation]]            "collation"
        //    [[Numeric]]              "numeric"              kn
        //    [[CaseFirst]]            "caseFirst"            kf

        // If the collator return the locale differ from what got requested, we stored
        // it in the collator->locale. Otherwise, we just use the one from the
        // collator.
        if String_::length(Self::locale(collator.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()) != 0
        {
            // Get the locale from collator->locale() since we know in some cases
            // collator won't be able to return the requested one, such as zh_CN.
            let locale_from_collator = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                Self::locale(collator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_locale_string_a0be2(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(locale_from_collator),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            );
        } else {
            // Just return from the collator for most of the cases that we can recover
            // from the collator.
            CreateDataPropertyForOptions_i8_ptr(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_locale_string_a0be2(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                <basic_string<i8>>::__Cr_c_str_const_e0295(locale),
            );
        }
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_usage_string_0f926(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            usage,
        );
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_sensitivity_string_825f1(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            sensitivity,
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ignorePunctuation_string_832ba(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            ignore_punctuation,
        );
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_collation_string_98683(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            collation,
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            numeric,
        );
        CreateDataPropertyForOptions_i8_ptr(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_caseFirst_string_6d28e(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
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
    let mut status = U_ZERO_ERROR;
    ((**(icu_collator as *const *const Collator_vtable)).setAttribute)(
        icu_collator,
        UCOL_NUMERIC_COLLATION,
        if numeric { UCOL_ON } else { UCOL_OFF },
        &raw mut status,
    );
}

pub unsafe fn SetCaseFirstOption(icu_collator: *mut Collator, case_first: CaseFirst) {
    let mut status = U_ZERO_ERROR;
    ((**(icu_collator as *const *const Collator_vtable)).setAttribute)(
        icu_collator,
        UCOL_CASE_FIRST,
        ToUColAttributeValue(case_first),
        &raw mut status,
    );
}

impl JSCollator {
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeHandle::<Self>::new_T_39::<Self>(Handle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !CoerceOptionsToObject(isolate, options_obj, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 4. Let usage be ? GetOption(options, "usage", "string", « "sort",
        // "search" », "sort").
        let maybe_usage = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_usage_string_0f926(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"sort".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"search".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [usage::SORT, usage::SEARCH],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(usage::SORT),
        );
        if maybe_usage.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        let usage = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_usage);
        // 9. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 10. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        // x. Let _collation_ be ? GetOption(_options_, *"collation"*, *"string"*,
        // *undefined*, *undefined*).
        let mut collation_str = DirectHandle::<String_>::new();
        let maybe_collation = GetStringOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_collation_string_98683(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut collation_str,
        );
        if maybe_collation.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        // Unfortunately needs to be a std::string because of Intl::IsValidCollation
        rt::local!(collation_stdstr, basic_string<i8>);
        <basic_string<i8>>::ctor(collation_stdstr);
        let _collation_stdstr = rt::guard(collation_stdstr);
        // x. If _collation_ is not *undefined*, then
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_collation) {
            {
                rt::temp!(t_1, basic_string<i8>);
                String_::ToStdString(t_1.p(), collation_str.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(collation_stdstr, t_1.live());
            }
            // 1. If _collation_ does not match the Unicode Locale Identifier `type`
            // nonterminal, throw a *RangeError* exception.
            if !JSLocale::Is38AlphaNumList(<basic_string<i8>>::to_string_view(collation_stdstr)) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError_MessageTemplate_T_T_1090::<InternalizedString, String_>(
                            Isolate::factory(isolate),
                            message_template::kInvalid,
                            FactoryBase::<Factory>::internal_collation_string_98683(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                            collation_str,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        // x. Set _opt_.[[co]] to _collation_.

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
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_numeric_string_fa658(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut numeric,
        );
        if found_numeric.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        // 14. Let caseFirst be ? GetOption(options, "caseFirst", "string",
        //     « "upper", "lower", "false" », undefined).
        let maybe_case_first = GetCaseFirst(isolate, options, service);
        if maybe_case_first.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        let case_first = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_case_first);
        // The relevant unicode extensions accepted by Collator as specified here:
        // https://tc39.es/ecma402/#sec-intl-collator-internal-slots
        //
        // 16. Let relevantExtensionKeys be %Collator%.[[RelevantExtensionKeys]].

        // 17. Let r be ResolveLocale(%Collator%.[[AvailableLocales]],
        // requestedLocales, opt, %Collator%.[[RelevantExtensionKeys]],
        // localeData).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_4, [basic_string<i8>; 3]);
            rt::temp!(t_3, set_string);
            rt::temp!(t_2, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_2.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_initializer_list_string_less_string_ref_e0677(
                        t_3.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin_: {
                                let a_5 = t_4.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::ctor_0(a_5, c"co".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_5.add(1), c"kn".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::ctor_0(a_5.add(2), c"kf".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_4.live()
                            } as *const basic_string<i8>,
                            __size_: 3,
                        },
                        rt::zeroed!(__Cr_less_755af<basic_string<i8>>),
                    );
                    t_3.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_2.live(), r)
        } {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 18. Set collator.[[Locale]] to r.[[locale]].
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        // 19. Let collation be r.[[co]].
        let mut status = U_ZERO_ERROR;
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_collation) {
            let co_extension_it =
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"co".as_ptr() as *const [i8; 3]);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                co_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                    &raw const co_extension_it,
                ))
                .second,
                collation_stdstr,
            ) && Intl::IsValidCollation(icu_locale, collation_stdstr)
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_6, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_6, c"co".as_ptr());
                        *v_6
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
        rt::local!(data_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(data_locale, icu_locale);
        let _data_locale = rt::guard(data_locale);
        if usage == usage::SEARCH {
            let mut set_status = U_ZERO_ERROR;
            setUnicodeKeywordValue(
                data_locale,
                {
                    rt::local!(v_7, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_7, c"co".as_ptr());
                    *v_7
                },
                {
                    rt::local!(v_8, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_8, c"search".as_ptr());
                    *v_8
                },
                &raw mut set_status,
            );
        } else if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_collation)
            && Intl::IsValidCollation(icu_locale, collation_stdstr)
        {
            setUnicodeKeywordValue(
                data_locale,
                {
                    rt::local!(v_9, StringPiece);
                    icu_78_ctor_i8_ptr_0e3bd(v_9, c"co".as_ptr());
                    *v_9
                },
                StringPiece::new_string_ref(collation_stdstr),
                &raw mut status,
            );
            if __Cr_op_eq_T_T_414b9::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"co".as_ptr() as *const [i8; 3]),
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_10, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_10, c"co".as_ptr());
                        *v_10
                    },
                    StringPiece::new_string_ref(collation_stdstr),
                    &raw mut status,
                );
            }
        }
        // 20. If collation is null, let collation be "default".
        // 21. Set collator.[[Collation]] to collation.
        //
        // We don't store the collation value as per the above two steps
        // here. The collation value can be looked up from icu::Collator on
        // demand, as part of Intl.Collator.prototype.resolvedOptions.

        let mut icu_collator = unique_ptr_Collator::new_165(icu_78_createInstance_Locale_ref_UErrorCode_ref_d99af(
            data_locale,
            &raw mut status,
        ));
        let _icu_collator = rt::guard(&raw mut icu_collator);
        if U_FAILURE(status) != 0
            || op_eq::<Collator, __Cr_default_delete_b7b17<Collator>>(icu_collator, std::ptr::null_mut::<rt::c_void>())
        {
            status = U_ZERO_ERROR;
            // Remove extensions and try again.
            rt::local!(no_extension_locale, Locale);
            ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
                no_extension_locale,
                getBaseName(data_locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
            let _no_extension_locale = rt::guard(no_extension_locale);
            unique_ptr_Collator::reset_Collator_ptr(
                &raw mut icu_collator,
                icu_78_createInstance_Locale_ref_UErrorCode_ref_d99af(no_extension_locale, &raw mut status),
            );
            if U_FAILURE(status) != 0
                || op_eq::<Collator, __Cr_default_delete_b7b17<Collator>>(
                    icu_collator,
                    std::ptr::null_mut::<rt::c_void>(),
                )
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::<Self>::new_NullMaybeType(kNullMaybe);
            }
        }
        rt::local!(collator_locale, Locale);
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
            map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"kn".as_ptr() as *const [i8; 3]);
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found_numeric) {
            SetNumericOption(icu_collator.get(), numeric);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                kn_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) && op_eq_i8_char_traits_i8_allocator_i8(
                &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                    &raw const kn_extension_it,
                ))
                .second,
                c"false".as_ptr(),
            ) == numeric
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_12, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_12, c"kn".as_ptr());
                        *v_12
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        } else if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            kn_extension_it,
            map_string_string::end::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw mut (*r).extensions),
        ) {
            SetNumericOption(
                icu_collator.get(),
                op_eq_i8_char_traits_i8_allocator_i8(
                    &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                        &raw const kn_extension_it,
                    ))
                    .second,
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
            map_string_string::find_i8_array_ref::<3>(&raw mut (*r).extensions, c"kf".as_ptr() as *const [i8; 3]);
        if case_first != case_first::kUndefined {
            SetCaseFirstOption(icu_collator.get(), case_first);
            if __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                basic_string<i8>,
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(
                kf_extension_it,
                map_string_string::end::<
                    __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
                >(&raw mut (*r).extensions),
            ) && case_first
                != ToCaseFirst(<basic_string<i8>>::__Cr_c_str_const_e0295(
                    &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                        &raw const kf_extension_it,
                    ))
                    .second,
                ))
            {
                setUnicodeKeywordValue(
                    icu_locale,
                    {
                        rt::local!(v_13, StringPiece);
                        icu_78_ctor_i8_ptr_0e3bd(v_13, c"kf".as_ptr());
                        *v_13
                    },
                    StringPiece::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        } else if __Cr_op_ne_T_T_c0603::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            kf_extension_it,
            map_string_string::end::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw mut (*r).extensions),
        ) {
            SetCaseFirstOption(
                icu_collator.get(),
                ToCaseFirst(<basic_string<i8>>::__Cr_c_str_const_e0295(
                    &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_arrow_const_f7497(
                        &raw const kf_extension_it,
                    ))
                    .second,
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
        let maybe_sensitivity = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_sensitivity_string_825f1(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"base".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"accent".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"case".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"variant".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                __elems_: [sensitivity::kBase, sensitivity::kAccent, sensitivity::kCase, sensitivity::kVariant],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(sensitivity::kUndefined),
        );
        if maybe_sensitivity.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        let mut sensitivity = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_sensitivity);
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
        let mut ignore_punctuation = false;
        let found_ignore_punctuation = GetBoolOption(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ignorePunctuation_string_832ba(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut ignore_punctuation,
        );
        if found_ignore_punctuation.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Self>::new();
        }
        // 28. Set collator.[[IgnorePunctuation]] to ignorePunctuation.

        // Note: The following implementation does not strictly follow the spec text
        // due to https://github.com/tc39/ecma402/issues/832
        // If the ignorePunctuation is not defined, instead of fall back
        // to default false, we just depend on ICU to default based on the
        // built in locale collation rule, which in "th" locale that is true
        // but false on other locales.
        if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found_ignore_punctuation) {
            status = U_ZERO_ERROR;
            let this_20 = icu_collator.op_arrow();
            ((**(this_20 as *const *const Collator_vtable)).setAttribute)(
                this_20,
                UCOL_ALTERNATE_HANDLING,
                if ignore_punctuation { UCOL_SHIFTED } else { UCOL_NON_IGNORABLE },
                &raw mut status,
            );
        }
        let managed_collator = Managed::<Collator>::From_shared_ptr_Collator(
            isolate,
            0,
            <shared_ptr<Collator>>::new_Collator_d3ae(&raw mut icu_collator),
            allocation_type::kYoung,
        );
        rt::local!(maybe_locale_str, Maybe<basic_string<i8>>);
        Intl::ToLanguageTag(maybe_locale_str, icu_locale);
        let _maybe_locale_str = rt::guard(maybe_locale_str);
        if Maybe::<basic_string<i8>>::v8_IsEmpty_const_0dcf9(maybe_locale_str) {
            return MaybeHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String_> = {
            rt::temp!(t_21, basic_string<i8>);
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Maybe::<basic_string<i8>>::v8_FromJust_const_731d2(t_21.p(), maybe_locale_str);
                        t_21.live()
                    }),
                    allocation_type::kYoung,
                ),
            )
        };
        // Now all properties are ready, so we can allocate the result object.
        let collator = internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_icu_collator(
            collator.internal_op_arrow_const_e867b().op_arrow(),
            managed_collator.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_locale(
            collator.internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 29. Return collator.
        MaybeHandle::<Self>::new_T_39::<Self>(collator)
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
        set_string::ctor(&raw mut (*this).set_);
        let mut num_locales: i32 = 0;
        let icu_available_locales = getAvailableLocales(&raw mut num_locales);
        let mut locales = vector_string::new();
        let _locales = rt::guard(&raw mut locales);
        vector_string::__Cr_reserve_usize_4df19(&raw mut locales, num_locales as usize);
        let mut i: i32 = 0;
        while i < num_locales {
            {
                rt::temp!(t_2, Maybe<basic_string<i8>>);
                rt::temp!(t_1, basic_string<i8>);
                Maybe::<basic_string<i8>>::v8_FromJust_7221e(t_1.p(), {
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
            set_string::__Cr_op_assign_set_string_ref_a9546(&raw mut (*this).set_, t_3.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const CollatorAvailableLocales_VTABLE.0.0.slots as *const rt::Table;
        set_string::__Cr_dtor_f64a5(&raw mut (*this).set_);
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl JSCollator {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        CollatorAvailableLocales::Get(LazyInstanceImpl_1469::base_Pointer_dd01c(
            JSCollator_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSCollator_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_1469> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollator {
    pub base: JSObject,
    pub icu_collator_: TaggedMember<Foreign>,
    pub bound_compare_: TaggedMember_Union_Undefined_JSFunction,
    pub locale_: TaggedMember<String_>,
}

impl JSCollator {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
