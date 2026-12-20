// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collator-inl.h, src/objects/js-collator.cc, src/objects/js-collator.h

use crate::experimental::redline::base::json_parser::Construct;
use crate::imports::{
    construct_copy, construct_from_str, construct_with_language, create_instance_2, get_available_locales,
    get_base_name, get_keyword_values_for_locale_2, set_unicode_keyword_value, strcmp,
};
use crate::include::v8_internal::ICU_COLLATOR_TAG;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::lib::map;
use crate::lib::array::{array, to_array_2, to_array_3, to_array_4};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapStringBasicStringString, __map_iterator, ne};
use crate::lib::memory::{
    UniquePtrCollator, UniquePtrStringEnumeration, allocator, default_delete, eq_unique_ptr, shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumerationVtable;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::uloc::ULOC_VALID_LOCALE;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, CollatorVtable};
use crate::lib::third_party::icu::source::i18n::unicode::ucol::{
    UCOL_ALTERNATE_HANDLING, UCOL_CASE_FIRST, UCOL_CASE_LEVEL, UCOL_LOWER_FIRST, UCOL_NON_IGNORABLE,
    UCOL_NORMALIZATION_MODE, UCOL_NUMERIC_COLLATION, UCOL_OFF, UCOL_ON, UCOL_PRIMARY, UCOL_QUATERNARY, UCOL_SECONDARY,
    UCOL_SHIFTED, UCOL_STRENGTH, UCOL_TERTIARY, UCOL_UPPER_FIRST, UColAttributeValue,
};
use crate::lib::tree::{TreeIteratorStringBasicStringConst, TreeNodeI8CharTraitsString, __tree_node};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::VectorStringAllocator;
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::src::base::lazy_instance::LazyInstanceImplCollatorAvailableLocales;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, MatcherOption, ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_bool_option, get_string_option, get_string_option_string_view_case_first,
    get_string_option_string_view_sensitivity, get_string_option_string_view_usage,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUndefinedUnionJSFunction};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberUndefinedJSFunction};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollator {
    pub base: JSObject,
    pub icu_collator: TaggedMember<Foreign>,
    pub bound_compare: TaggedMemberUndefinedJSFunction,
    pub locale: TaggedMember<String>,
}

impl JSCollator {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn icu_collator(this: *const Self) -> Tagged<Managed<Collator>> {
        cast::<Tagged<Foreign>, Tagged<Managed<Collator>>, Managed<Collator>, Foreign>((*this).icu_collator.load())
    }

    #[inline]
    pub unsafe fn set_icu_collator(this: *mut Self, value: Tagged<Managed<Collator>>, mode: WriteBarrierMode) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_collator,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<Collator>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_compare(this: *const Self) -> TaggedUndefinedUnionJSFunction { (*this).bound_compare.load_2() }

    #[inline]
    pub unsafe fn set_bound_compare(this: *mut Self, value: TaggedUndefinedUnionJSFunction, mode: WriteBarrierMode) {
        TaggedMemberUndefinedJSFunction::store_heap_object_ptr(
            &raw mut (*this).bound_compare,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Usage {
    SORT,
    SEARCH,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sensitivity {
    Base,
    Accent,
    Case,
    Variant,
    Undefined,
}

/// enum for "caseFirst" option.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CaseFirst {
    Undefined,
    Upper,
    Lower,
    False,
}

pub unsafe fn get_case_first(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<CaseFirst> {
    get_string_option_string_view_case_first(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::case_first_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
            *const [basic_string_view<i8, CharTraitsI8>; 3],
            basic_string_view<i8, CharTraitsI8>,
        >(&[
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"upper".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"lower".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"false".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<CaseFirst, *const CaseFirst>::from_array_arr::<3>(&array::<CaseFirst, 3> {
            __elems: [CaseFirst::Upper, CaseFirst::Lower, CaseFirst::False],
        }),
        optional::<CaseFirst>::from_v(CaseFirst::Undefined),
    )
}

/// TODO(gsathya): Consider internalizing the value strings.
pub unsafe fn create_data_property_for_options(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    key: DirectHandle<String>,
    value: *const i8,
) {
    let value_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
        AllocationType::Young,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
        DirectHandle::<Name>::from_direct_handle(key),
        DirectHandle::<Object>::from_direct_handle(value_str),
        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
    );
}

pub unsafe fn create_data_property_for_options_bool(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    key: DirectHandle<String>,
    value: bool,
) {
    let value_obj = DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
        DirectHandle::<Name>::from_direct_handle(key),
        value_obj,
        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
    );
}

impl JSCollator {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
    pub unsafe fn resolved_options(isolate: *mut Isolate, collator: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        rt::scoped!(
            ManagedPtr<Collator>,
            icu_collator = Managed::<Collator>::ptr::<{ ICU_COLLATOR_TAG }>(
                Self::icu_collator(collator.arrow().arrow().arrow()).arrow()
            )
        );
        let mut status = U_ZERO_ERROR;
        let object = ManagedPtr::<Collator>::arrow(&raw mut icu_collator) as *const Collator;
        let numeric = ((**(object as *const *const CollatorVtable)).get_attribute)(
            object,
            UCOL_NUMERIC_COLLATION,
            &raw mut status,
        ) == UCOL_ON;
        status = U_ZERO_ERROR;
        let object_2 = ManagedPtr::<Collator>::arrow(&raw mut icu_collator) as *const Collator;
        let case_first: *const i8 = match ((**(object_2 as *const *const CollatorVtable)).get_attribute)(
            object_2,
            UCOL_CASE_FIRST,
            &raw mut status,
        ) {
            UCOL_LOWER_FIRST => c"lower".as_ptr(),
            UCOL_UPPER_FIRST => c"upper".as_ptr(),
            _ => c"false".as_ptr(),
        };
        status = U_ZERO_ERROR;
        let object_3 = ManagedPtr::<Collator>::arrow(&raw mut icu_collator) as *const Collator;
        let sensitivity: *const i8 = match ((**(object_3 as *const *const CollatorVtable)).get_attribute)(
            object_3,
            UCOL_STRENGTH,
            &raw mut status,
        ) {
            UCOL_PRIMARY => {
                status = U_ZERO_ERROR;
                // case level: true + s1 -> case, s1 -> base.
                let object_4 = ManagedPtr::<Collator>::arrow(&raw mut icu_collator) as *const Collator;
                if UCOL_ON
                    == ((**(object_4 as *const *const CollatorVtable)).get_attribute)(
                        object_4,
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
        let object_4 = ManagedPtr::<Collator>::arrow(&raw mut icu_collator) as *const Collator;
        let ignore_punctuation = ((**(object_4 as *const *const CollatorVtable)).get_attribute)(
            object_4,
            UCOL_ALTERNATE_HANDLING,
            &raw mut status,
        ) == UCOL_SHIFTED;
        status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        let object_5 = ManagedPtr::<Collator>::arrow(&raw mut icu_collator) as *const Collator;
        ((**(object_5 as *const *const CollatorVtable)).get_locale)(
            icu_locale,
            object_5,
            ULOC_VALID_LOCALE,
            &raw mut status,
        );
        let _icu_locale = rt::guard(icu_locale);
        let mut collation: *const i8 = c"default".as_ptr();
        let mut usage: *const i8 = c"sort".as_ptr();
        let collation_key: *const i8 = c"co".as_ptr();
        status = U_ZERO_ERROR;
        let mut collation_value = rt::room!(basic_string<i8>);
        Locale::get_unicode_keyword_value(
            &raw mut collation_value,
            icu_locale,
            {
                rt::local!(StringPiece, v = construct_from_str(collation_key));
                *v
            },
            &raw mut status,
        );
        let _collation_value = rt::guard(&raw mut collation_value);
        rt::object!(basic_string<i8>, locale = <basic_string<i8>>::construct());
        if u_success(status) != 0 {
            if eq_str(&raw const collation_value, c"search".as_ptr()) {
                usage = c"search".as_ptr();
                // Search is disallowed as a collation value per spec. Let's
                // use `default`, instead.
                //
                // https://tc39.es/ecma402/#sec-properties-of-intl-collator-instances
                collation = c"default".as_ptr();
                // We clone the icu::Locale because we don't want the
                // icu_collator to be affected when we remove the collation key
                // below.
                rt::object!(Locale, new_icu_locale = construct_copy(icu_locale));
                // The spec forbids the search as a collation value in the
                // locale tag, so let's filter it out.
                status = U_ZERO_ERROR;
                set_unicode_keyword_value(
                    new_icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(collation_key));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
                {
                    rt::temp!(t, Maybe<basic_string<i8>>);
                    rt::temp!(t_2, basic_string<i8>);
                    Maybe::<basic_string<i8>>::from_just_mut_string(t_2.p(), {
                        Intl::to_language_tag(t.p(), new_icu_locale);
                        t.live()
                    });
                    <basic_string<i8>>::assign_move(locale, t_2.live());
                }
            } else {
                collation = <basic_string<i8>>::c_str(&raw const collation_value);
                {
                    rt::temp!(t, Maybe<basic_string<i8>>);
                    rt::temp!(t_2, basic_string<i8>);
                    Maybe::<basic_string<i8>>::from_just_mut_string(t_2.p(), {
                        Intl::to_language_tag(t.p(), icu_locale);
                        t.live()
                    });
                    <basic_string<i8>>::assign_move(locale, t_2.live());
                }
            }
        } else {
            // Find the default collator of the locale
            status = U_ZERO_ERROR;
            rt::scoped!(
                UniquePtrStringEnumeration,
                enumeration = UniquePtrStringEnumeration::with_p(get_keyword_values_for_locale_2(
                    c"collation".as_ptr(),
                    icu_locale,
                    true as i8,
                    &raw mut status
                ))
            );
            if u_success(status) != 0 {
                let object_6 = enumeration.arrow();
                let item: *const i8 = ((**(object_6 as *const *const StringEnumerationVtable)).next)(
                    object_6,
                    std::ptr::null_mut::<i32>(),
                    &raw mut status,
                );
                if u_success(status) != 0 && strcmp(item, c"standard".as_ptr()) != 0 {
                    <basic_string<i8>>::assign_str_2(&raw mut collation_value, item);
                    collation = <basic_string<i8>>::c_str(&raw const collation_value);
                }
            }
            {
                rt::temp!(t, Maybe<basic_string<i8>>);
                rt::temp!(t_2, basic_string<i8>);
                Maybe::<basic_string<i8>>::from_just_mut_string(t_2.p(), {
                    Intl::to_language_tag(t.p(), icu_locale);
                    t.live()
                });
                <basic_string<i8>>::assign_move(locale, t_2.live());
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
        if String::length(Self::locale(collator.arrow().arrow().arrow()).arrow()) != 0 {
            // Get the locale from collator->locale() since we know in some cases
            // collator won't be able to return the requested one, such as zh_CN.
            let locale_from_collator =
                DirectHandle::<String>::with_object(Self::locale(collator.arrow().arrow().arrow()), isolate);
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::locale_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::from_direct_handle(locale_from_collator),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
        } else {
            // Just return from the collator for most of the cases that we can recover
            // from the collator.
            create_data_property_for_options(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::locale_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                <basic_string<i8>>::c_str(locale),
            );
        }
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::usage_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            usage,
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::sensitivity_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            sensitivity,
        );
        create_data_property_for_options_bool(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::ignore_punctuation_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            ignore_punctuation,
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::collation_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            collation,
        );
        create_data_property_for_options_bool(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            numeric,
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::case_first_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            case_first,
        );
        options
    }
}

pub unsafe fn to_case_first(str_: *const i8) -> CaseFirst {
    if strcmp(str_, c"upper".as_ptr()) == 0 {
        return CaseFirst::Upper;
    }
    if strcmp(str_, c"lower".as_ptr()) == 0 {
        return CaseFirst::Lower;
    }
    if strcmp(str_, c"false".as_ptr()) == 0 {
        return CaseFirst::False;
    }
    CaseFirst::Undefined
}

pub unsafe fn to_u_col_attribute_value(case_first: CaseFirst) -> UColAttributeValue {
    match case_first {
        CaseFirst::Upper => UCOL_UPPER_FIRST,
        CaseFirst::Lower => UCOL_LOWER_FIRST,
        CaseFirst::False | CaseFirst::Undefined => UCOL_OFF,
    }
}

pub unsafe fn set_numeric_option(icu_collator: *mut Collator, numeric: bool) {
    let mut status = U_ZERO_ERROR;
    ((**(icu_collator as *const *const CollatorVtable)).set_attribute)(
        icu_collator,
        UCOL_NUMERIC_COLLATION,
        if numeric { UCOL_ON } else { UCOL_OFF },
        &raw mut status,
    );
}

pub unsafe fn set_case_first_option(icu_collator: *mut Collator, case_first: CaseFirst) {
    let mut status = U_ZERO_ERROR;
    ((**(icu_collator as *const *const CollatorVtable)).set_attribute)(
        icu_collator,
        UCOL_CASE_FIRST,
        to_u_col_attribute_value(case_first),
        &raw mut status,
    );
}

impl JSCollator {
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeHandle::<Self>::from_handle::<Self>(Handle::<Self>::new());
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !coerce_options_to_object(isolate, options_obj, service).to(&raw mut options) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let usage be ? GetOption(options, "usage", "string", « "sort",
        // "search" », "sort").
        let maybe_usage = get_string_option_string_view_usage(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::usage_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sort".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"search".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<Usage, *const Usage>::from_array_arr::<2>(&array::<Usage, 2> {
                __elems: [Usage::SORT, Usage::SEARCH],
            }),
            optional::<Usage>::from_v(Usage::SORT),
        );
        maybe_return!(maybe_usage, MaybeHandle::<Self>::new());
        let usage = Maybe::<Usage>::from_just(&raw const maybe_usage);
        // 9. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 10. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeHandle::<Self>::new());
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        // x. Let _collation_ be ? GetOption(_options_, *"collation"*, *"string"*,
        // *undefined*, *undefined*).
        let mut collation_str = DirectHandle::<String>::new();
        let maybe_collation = get_string_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::collation_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            &raw mut collation_str,
        );
        maybe_return!(maybe_collation, MaybeHandle::<Self>::new());
        // Unfortunately needs to be a std::string because of Intl::is_valid_collation
        rt::object!(basic_string<i8>, collation_stdstr = <basic_string<i8>>::construct());
        // x. If _collation_ is not *undefined*, then
        if Maybe::<bool>::from_just(&raw const maybe_collation) {
            {
                rt::temp!(t, basic_string<i8>);
                String::to_std_string(t.p(), collation_str.arrow().arrow().arrow());
                <basic_string<i8>>::assign_move(collation_stdstr, t.live());
            }
            // 1. If _collation_ does not match the Unicode Locale Identifier `type`
            // nonterminal, throw a *range_error* exception.
            if !JSLocale::is38_alpha_num_list(<basic_string<i8>>::to_string_view(collation_stdstr)) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_handle_direct_handle::<String>(
                            Isolate::factory(isolate),
                            MessageTemplate::Invalid,
                            FactoryBase::<Factory>::collation_string(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                            collation_str,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // x. Set _opt_.[[co]] to _collation_.

        // 11. Let numeric be ? GetOption(options, "numeric", "boolean",
        // undefined, undefined).
        // 12. If numeric is not undefined, then
        //    a. Let numeric be ! ToString(numeric).
        //
        // Note: We omit the ToString(numeric) operation as it's not
        // observable. get_bool_option returns a Boolean and
        // ToString(Boolean) is not side-effecting.
        //
        // 13. Set opt.[[kn]] to numeric.
        let mut numeric = false;
        let found_numeric = get_bool_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::numeric_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            &raw mut numeric,
        );
        maybe_return!(found_numeric, MaybeHandle::<Self>::new());
        // 14. Let caseFirst be ? GetOption(options, "caseFirst", "string",
        //     « "upper", "lower", "false" », undefined).
        let maybe_case_first = get_case_first(isolate, options, service);
        maybe_return!(maybe_case_first, MaybeHandle::<Self>::new());
        let case_first = Maybe::<CaseFirst>::from_just(&raw const maybe_case_first);
        // The relevant unicode extensions accepted by Collator as specified here:
        // https://tc39.es/ecma402/#sec-intl-collator-internal-slots
        //
        // 16. Let relevantExtensionKeys be %Collator%.[[RelevantExtensionKeys]].

        // 17. Let r be ResolveLocale(%Collator%.[[AvailableLocales]],
        // requestedLocales, opt, %Collator%.[[RelevantExtensionKeys]],
        // localeData).
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, [basic_string<i8>; 3]);
            rt::temp!(t_3, SetStringString);
            rt::temp!(t_2, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_2.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct_with_il_string_2(
                        t_3.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"co".as_ptr(), rt::zeroed!(allocator<i8>));
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"kn".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"kf".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                        rt::zeroed!(less<basic_string<i8>>),
                    );
                    t_3.live()
                },
            );
            !Maybe::<ResolvedLocale>::to_ptr(t_2.live(), r)
        } {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 18. Set collator.[[Locale]] to r.[[locale]].
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        // 19. Let collation be r.[[co]].
        let mut status = U_ZERO_ERROR;
        if Maybe::<bool>::from_just(&raw const maybe_collation) {
            let co_extension_it =
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"co\0"));
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(co_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && !eq(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                        &raw const co_extension_it,
                    ))
                    .second,
                    collation_stdstr,
                )
                && Intl::is_valid_collation(icu_locale, collation_stdstr)
            {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"co".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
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
        rt::object!(Locale, data_locale = construct_copy(icu_locale));
        if matches!(usage, Usage::SEARCH) {
            let mut set_status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                data_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"co".as_ptr()));
                    *v
                },
                {
                    rt::local!(StringPiece, v = construct_from_str(c"search".as_ptr()));
                    *v
                },
                &raw mut set_status,
            );
        } else if Maybe::<bool>::from_just(&raw const maybe_collation)
            && Intl::is_valid_collation(icu_locale, collation_stdstr)
        {
            set_unicode_keyword_value(
                data_locale,
                {
                    rt::local!(StringPiece, v = construct_from_str(c"co".as_ptr()));
                    *v
                },
                StringPiece::from_string(collation_stdstr),
                &raw mut status,
            );
            if map::eq::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(
                MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"co\0")),
                MapStringBasicStringString::end_4(&raw mut (*r).extensions),
            ) {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"co".as_ptr()));
                        *v
                    },
                    StringPiece::from_string(collation_stdstr),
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

        rt::scoped!(
            UniquePtrCollator,
            icu_collator = UniquePtrCollator::with_p(create_instance_2(data_locale, &raw mut status))
        );
        if u_failure(status) != 0
            || eq_unique_ptr::<Collator, default_delete<Collator>>(icu_collator, std::ptr::null_mut::<rt::c_void>())
        {
            status = U_ZERO_ERROR;
            // Remove extensions and try again.
            rt::object!(
                Locale,
                no_extension_locale = construct_with_language(
                    get_base_name(data_locale),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>()
                )
            );
            UniquePtrCollator::reset_collator(
                &raw mut icu_collator,
                create_instance_2(no_extension_locale, &raw mut status),
            );
            if u_failure(status) != 0
                || eq_unique_ptr::<Collator, default_delete<Collator>>(icu_collator, std::ptr::null_mut::<rt::c_void>())
            {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        rt::local!(collator_locale, Locale);
        let object = icu_collator.arrow() as *const Collator;
        ((**(object as *const *const CollatorVtable)).get_locale)(
            collator_locale,
            object,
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
            MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"kn\0"));
        if Maybe::<bool>::from_just(&raw const found_numeric) {
            set_numeric_option(icu_collator.get(), numeric);
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(kn_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && eq_str(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                        &raw const kn_extension_it,
                    ))
                    .second,
                    c"false".as_ptr(),
                ) == numeric
            {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"kn".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        } else if ne::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(kn_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
        {
            set_numeric_option(
                icu_collator.get(),
                eq_str(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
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
            MapStringBasicStringString::find_less::<[i8; 3]>(&raw mut (*r).extensions, rt::literal(b"kf\0"));
        if !matches!(case_first, CaseFirst::Undefined) {
            set_case_first_option(icu_collator.get(), case_first);
            if ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(kf_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
                && case_first
                    != to_case_first(<basic_string<i8>>::c_str(
                        &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
                            &raw const kf_extension_it,
                        ))
                        .second,
                    ))
            {
                set_unicode_keyword_value(
                    icu_locale,
                    {
                        rt::local!(StringPiece, v = construct_from_str(c"kf".as_ptr()));
                        *v
                    },
                    StringPiece::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    &raw mut status,
                );
            }
        } else if ne::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(kf_extension_it, MapStringBasicStringString::end_4(&raw mut (*r).extensions))
        {
            set_case_first_option(
                icu_collator.get(),
                to_case_first(<basic_string<i8>>::c_str(
                    &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(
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
        let object_2 = icu_collator.arrow();
        ((**(object_2 as *const *const CollatorVtable)).set_attribute)(
            object_2,
            UCOL_NORMALIZATION_MODE,
            UCOL_ON,
            &raw mut status,
        );
        // 24. Let sensitivity be ? GetOption(options, "sensitivity",
        // "string", « "base", "accent", "case", "variant" », undefined).
        let maybe_sensitivity = get_string_option_string_view_sensitivity(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::sensitivity_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                *const [basic_string_view<i8, CharTraitsI8>; 4],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"base".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"accent".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"case".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"variant".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<Sensitivity, *const Sensitivity>::from_array_arr::<4>(&array::<Sensitivity, 4> {
                __elems: [Sensitivity::Base, Sensitivity::Accent, Sensitivity::Case, Sensitivity::Variant],
            }),
            optional::<Sensitivity>::from_v(Sensitivity::Undefined),
        );
        maybe_return!(maybe_sensitivity, MaybeHandle::<Self>::new());
        let mut sensitivity = Maybe::<Sensitivity>::from_just(&raw const maybe_sensitivity);
        // 25. If sensitivity is undefined, then
        if matches!(sensitivity, Sensitivity::Undefined) {
            // 25. a. If usage is "sort", then
            if matches!(usage, Usage::SORT) {
                // 25. a. i. Let sensitivity be "variant".
                sensitivity = Sensitivity::Variant;
            }
        }
        // 26. Set collator.[[Sensitivity]] to sensitivity.
        match sensitivity {
            Sensitivity::Base => {
                let object_3 = icu_collator.arrow();
                ((**(object_3 as *const *const CollatorVtable)).set_strength)(object_3, Collator::PRIMARY);
            }
            Sensitivity::Accent => {
                let object_3 = icu_collator.arrow();
                ((**(object_3 as *const *const CollatorVtable)).set_strength)(object_3, Collator::SECONDARY);
            }
            Sensitivity::Case => {
                let object_3 = icu_collator.arrow();
                ((**(object_3 as *const *const CollatorVtable)).set_strength)(object_3, Collator::PRIMARY);
                status = U_ZERO_ERROR;
                let object_4 = icu_collator.arrow();
                ((**(object_4 as *const *const CollatorVtable)).set_attribute)(
                    object_4,
                    UCOL_CASE_LEVEL,
                    UCOL_ON,
                    &raw mut status,
                );
            }
            Sensitivity::Variant => {
                let object_3 = icu_collator.arrow();
                ((**(object_3 as *const *const CollatorVtable)).set_strength)(object_3, Collator::TERTIARY);
            }
            Sensitivity::Undefined => {}
        }
        // 27.Let ignorePunctuation be ? GetOption(options,
        // "ignorePunctuation", "boolean", undefined, false).
        let mut ignore_punctuation = false;
        let found_ignore_punctuation = get_bool_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::ignore_punctuation_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            &raw mut ignore_punctuation,
        );
        maybe_return!(found_ignore_punctuation, MaybeHandle::<Self>::new());
        // 28. Set collator.[[IgnorePunctuation]] to ignorePunctuation.

        // Note: The following implementation does not strictly follow the spec text
        // due to https://github.com/tc39/ecma402/issues/832
        // If the ignorePunctuation is not defined, instead of fall back
        // to default false, we just depend on ICU to default based on the
        // built in locale collation rule, which in "th" locale that is true
        // but false on other locales.
        if Maybe::<bool>::from_just(&raw const found_ignore_punctuation) {
            status = U_ZERO_ERROR;
            let object_3 = icu_collator.arrow();
            ((**(object_3 as *const *const CollatorVtable)).set_attribute)(
                object_3,
                UCOL_ALTERNATE_HANDLING,
                if ignore_punctuation { UCOL_SHIFTED } else { UCOL_NON_IGNORABLE },
                &raw mut status,
            );
        }
        let managed_collator = Managed::<Collator>::from(
            isolate,
            0,
            <shared_ptr<Collator>>::from_unique_ptr(&raw mut icu_collator),
            AllocationType::Young,
        );
        rt::object!(Maybe<basic_string<i8>>, maybe_locale_str = Intl::to_language_tag(icu_locale));
        if Maybe::<basic_string<i8>>::is_empty_2(maybe_locale_str) {
            return MaybeHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, basic_string<i8>);
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str({
                    Maybe::<basic_string<i8>>::from_just_2(t.p(), maybe_locale_str);
                    t.live()
                }),
                AllocationType::Young,
            ))
        };
        // Now all properties are ready, so we can allocate the result object.
        let collator = cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
        );
        Self::set_icu_collator(
            collator.arrow().arrow(),
            managed_collator.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_locale(collator.arrow().arrow(), locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 29. Return collator.
        MaybeHandle::from_handle::<Self>(collator)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollatorAvailableLocales {
    pub vptr: *const rt::Table,
    pub set: SetStringString,
}

impl CollatorAvailableLocales {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const COLLATOR_AVAILABLE_LOCALES_VTABLE.0.0.slots as *const rt::Table;
        SetStringString::construct(&raw mut (*this).set);
        let mut num_locales: i32 = 0;
        let icu_available_locales = get_available_locales(&raw mut num_locales);
        rt::scoped!(VectorStringAllocator, locales = VectorStringAllocator::new());
        VectorStringAllocator::reserve(&raw mut locales, num_locales as usize);
        let mut i: i32 = 0;
        while i < num_locales {
            {
                rt::temp!(t, Maybe<basic_string<i8>>);
                rt::temp!(t_2, basic_string<i8>);
                Maybe::<basic_string<i8>>::from_just_mut_string(t_2.p(), {
                    Intl::to_language_tag(t.p(), icu_available_locales.offset(i as isize));
                    t.live()
                });
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut locales, t_2.live());
            }
            i += 1;
        }
        {
            rt::temp!(t, SetStringString);
            Intl::build_locale_set(t.p(), &raw const locales, c"icudt78l-coll".as_ptr(), std::ptr::null::<i8>());
            SetStringString::assign_move_set_move::<TreeNodeI8CharTraitsString>(&raw mut (*this).set, t.live());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const COLLATOR_AVAILABLE_LOCALES_VTABLE.0.0.slots as *const rt::Table;
        SetStringString::destroy_3(&raw mut (*this).set);
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const SetStringString { &raw const (*this).set }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollatorAvailableLocalesVtable {
    pub destroy: unsafe fn(*mut CollatorAvailableLocales),
    pub delete: unsafe fn(*mut CollatorAvailableLocales),
}

pub static COLLATOR_AVAILABLE_LOCALES_VTABLE: rt::Const<(rt::VTable<CollatorAvailableLocalesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollatorAvailableLocalesVtable {
            destroy: CollatorAvailableLocales::destroy,
            delete: |p0| unsafe {
                CollatorAvailableLocales::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Construct for CollatorAvailableLocales {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CollatorAvailableLocales::construct(this) }
}

impl JSCollator {
    pub unsafe fn get_available_locales() -> *const SetStringString {
        CollatorAvailableLocales::get(LazyInstanceImplCollatorAvailableLocales::pointer::<32>(AVAILABLE_LOCALES.p()))
    }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCollatorAvailableLocales> = rt::Global::zeroed();
