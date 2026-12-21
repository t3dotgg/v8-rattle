// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-collator-inl.h, src/objects/js-collator.cc, src/objects/js-collator.h

use std::ptr;
use crate::imports::{
    construct_copy, construct_from_str, construct_with_language, create_instance_2, get_available_locales,
    get_base_name, get_keyword_values_for_locale_2, set_unicode_keyword_value, strcmp,
};
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::lib::map;
use crate::lib::array::{array, to_array_2, to_array_3, to_array_4};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::ne;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::{eq, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::uloc::ULOC_VALID_LOCALE;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, CollatorVtable};
use crate::lib::third_party::icu::source::i18n::unicode::ucol::{
    UCOL_ALTERNATE_HANDLING, UCOL_CASE_FIRST, UCOL_CASE_LEVEL, UCOL_LOWER_FIRST, UCOL_NON_IGNORABLE,
    UCOL_NORMALIZATION_MODE, UCOL_NUMERIC_COLLATION, UCOL_OFF, UCOL_ON, UCOL_PRIMARY, UCOL_QUATERNARY, UCOL_SECONDARY,
    UCOL_SHIFTED, UCOL_STRENGTH, UCOL_TERTIARY, UCOL_UPPER_FIRST, UColAttributeValue,
};
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::{DefaultConstructTrait, LazyInstanceImpl};
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_3, maybe_return, throw_new_error_2};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_bool_option, get_string_option, get_string_option_string_view,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCollator {
    pub base: JSObject,
    pub icu_collator: TaggedMember<Foreign>,
    pub bound_compare: TaggedMember<Union<Undefined, JSFunction>>,
    pub locale: TaggedMember<String>,
}

rt::derives!(JSCollator, base: JSObject);

impl JSCollator {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn icu_collator(&self) -> Tagged<Managed<Collator>> {
        cast::<Managed<Collator>, Foreign, _, _>(self.icu_collator.load())
    }

    #[inline]
    pub unsafe fn set_icu_collator(&self, value: Tagged<Managed<Collator>>, mode: WriteBarrierMode) {
        self.icu_collator.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn bound_compare(&self) -> TaggedUnion<Union<Undefined, JSFunction>> { self.bound_compare.load_2() }

    #[inline]
    pub unsafe fn set_bound_compare(&self, value: TaggedUnion<Union<Undefined, JSFunction>>, mode: WriteBarrierMode) {
        self.bound_compare.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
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
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<CaseFirst> {
    get_string_option_string_view::<CaseFirst>(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().case_first_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
            string_view::of(c"upper"),
            string_view::of(c"lower"),
            string_view::of(c"false"),
        ])))),
        span::from_array(Ptr::to(&mut array::<CaseFirst, 3> {
            __elems: [CaseFirst::Upper, CaseFirst::Lower, CaseFirst::False],
        })),
        optional_2::from_value(CaseFirst::Undefined),
    )
}

/// TODO(gsathya): Consider internalizing the value strings.
pub unsafe fn create_data_property_for_options(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSObject>,
    key: DirectHandle<String>,
    value: Ptr<i8>,
) {
    rt::dcheck!(!value.is_null());
    let value_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(value, AllocationType::Young),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::from_direct_handle_js_object(options),
        DirectHandle::from_direct_handle(key),
        DirectHandle::from_direct_handle(value_str),
        just(ShouldThrow::DontThrow),
    );
    // DCHECK(maybe.from_just());
}

pub unsafe fn create_data_property_for_options_bool(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSObject>,
    key: DirectHandle<String>,
    value: bool,
) {
    let value_obj = DirectHandle::<Object, Handle<Object>>::from_handle_boolean(isolate.factory().to_boolean(value));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::from_direct_handle_js_object(options),
        DirectHandle::from_direct_handle(key),
        value_obj,
        just(ShouldThrow::DontThrow),
    );
    // DCHECK(maybe.from_just());
}

impl JSCollator {
    /// https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, collator: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let options = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        rt::scoped!(ManagedPtr<Collator>, icu_collator = collator.icu_collator().ptr_collator());
        rt::dcheck!(!icu_collator.eq(Ptr::null()));
        let mut status = U_ZERO_ERROR;
        let object = icu_collator.arrow();
        let numeric = ((*object.cast::<Ptr<CollatorVtable>>()).get_attribute)(
            object.raw(),
            UCOL_NUMERIC_COLLATION,
            status.p().raw(),
        ) == UCOL_ON;
        rt::dcheck!(u_success(status) != 0);
        status = U_ZERO_ERROR;
        let object_2 = icu_collator.arrow();
        let case_first: Ptr<i8> = match ((*object_2.cast::<Ptr<CollatorVtable>>()).get_attribute)(
            object_2.raw(),
            UCOL_CASE_FIRST,
            status.p().raw(),
        ) {
            UCOL_LOWER_FIRST => c"lower".p(),
            UCOL_UPPER_FIRST => c"upper".p(),
            _ => c"false".p(),
        };
        rt::dcheck!(u_success(status) != 0);
        status = U_ZERO_ERROR;
        let object_3 = icu_collator.arrow();
        let sensitivity: Ptr<i8> = match ((*object_3.cast::<Ptr<CollatorVtable>>()).get_attribute)(
            object_3.raw(),
            UCOL_STRENGTH,
            status.p().raw(),
        ) {
            UCOL_PRIMARY => {
                rt::dcheck!(u_success(status) != 0);
                status = U_ZERO_ERROR;
                // case level: true + s1 -> case, s1 -> base.
                let object_4 = icu_collator.arrow();
                if UCOL_ON
                    == ((*object_4.cast::<Ptr<CollatorVtable>>()).get_attribute)(
                        object_4.raw(),
                        UCOL_CASE_LEVEL,
                        status.p().raw(),
                    )
                {
                    c"case".p()
                } else {
                    c"base".p()
                }
            }
            UCOL_SECONDARY => c"accent".p(),
            UCOL_TERTIARY => c"variant".p(),
            UCOL_QUATERNARY => {
                // We shouldn't get quaternary and identical from ICU, but if we do
                // put them into variant.
                c"variant".p()
            }
            _ => c"variant".p(),
        };
        rt::dcheck!(u_success(status) != 0);
        status = U_ZERO_ERROR;
        let object_4 = icu_collator.arrow();
        let ignore_punctuation = ((*object_4.cast::<Ptr<CollatorVtable>>()).get_attribute)(
            object_4.raw(),
            UCOL_ALTERNATE_HANDLING,
            status.p().raw(),
        ) == UCOL_SHIFTED;
        rt::dcheck!(u_success(status) != 0);
        status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        let object_5 = icu_collator.arrow();
        ((*object_5.cast::<Ptr<CollatorVtable>>()).get_locale)(
            icu_locale.raw(),
            object_5.raw(),
            ULOC_VALID_LOCALE,
            status.p().raw(),
        );
        let _icu_locale = rt::guard(icu_locale);
        rt::dcheck!(u_success(status) != 0);
        let mut collation = c"default".p();
        let mut usage = c"sort".p();
        let collation_key = c"co".p();
        status = U_ZERO_ERROR;
        rt::object!(string, mut collation_value = icu_locale.get_unicode_keyword_value({
            rt::local!(v, StringPiece);
            construct_from_str(v.raw(), collation_key.raw());
            *v
        }, status.p()));
        rt::scoped!(string, locale = string::new());
        if u_success(status) != 0 {
            if eq_str(collation_value.p(), c"search".p()) {
                usage = c"search".p();
                // Search is disallowed as a collation value per spec. Let's
                // use `default`, instead.
                //
                // https://tc39.es/ecma402/#sec-properties-of-intl-collator-instances
                collation = c"default".p();
                // We clone the icu::Locale because we don't want the
                // icu_collator to be affected when we remove the collation key
                // below.
                rt::local!(new_icu_locale, Locale);
                construct_copy(new_icu_locale.raw(), icu_locale.raw());
                let _new_icu_locale = rt::guard(new_icu_locale);
                // The spec forbids the search as a collation value in the
                // locale tag, so let's filter it out.
                status = U_ZERO_ERROR;
                set_unicode_keyword_value(
                    new_icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), collation_key.raw());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
                rt::object!(Maybe<string>, t = Intl::to_language_tag(new_icu_locale));
                rt::object!(string, t_2 = t.from_just_move_string());
                locale.assign_move(t_2);
            } else {
                collation = collation_value.c_str();
                rt::object!(Maybe<string>, t = Intl::to_language_tag(icu_locale));
                rt::object!(string, t_2 = t.from_just_move_string());
                locale.assign_move(t_2);
            }
        } else {
            // Find the default collator of the locale
            status = U_ZERO_ERROR;
            rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keyword_values_for_locale_2(c"collation".as_ptr(), icu_locale.raw(), true as i8, status.p().raw()))));
            if u_success(status) != 0 {
                let object_6 = enumeration.arrow();
                let item = Ptr::new(((*object_6.cast::<Ptr<StringEnumerationVtable>>()).next)(
                    object_6.raw(),
                    ptr::null_mut(),
                    status.p().raw(),
                ));
                if u_success(status) != 0 && strcmp(item.raw(), c"standard".as_ptr()) != 0 {
                    collation_value.assign_str_2(item);
                    collation = collation_value.c_str();
                }
            }
            rt::object!(Maybe<string>, t = Intl::to_language_tag(icu_locale));
            rt::object!(string, t_2 = t.from_just_move_string());
            locale.assign_move(t_2);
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
        if collator.locale().length() != 0 {
            // Get the locale from collator->locale() since we know in some cases
            // collator won't be able to return the requested one, such as zh_CN.
            let locale_from_collator = <DirectHandle<String>>::with_object(collator.locale(), isolate);
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_handle_internalized_string(isolate.factory().locale_string()),
                DirectHandle::from_direct_handle(locale_from_collator),
                just(ShouldThrow::DontThrow),
            );
        // DCHECK(maybe.from_just());
        } else {
            // Just return from the collator for most of the cases that we can recover
            // from the collator.
            create_data_property_for_options(
                isolate,
                options,
                DirectHandle::from_handle_internalized_string(isolate.factory().locale_string()),
                locale.c_str(),
            );
        }
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().usage_string()),
            usage,
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().sensitivity_string()),
            sensitivity,
        );
        create_data_property_for_options_bool(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().ignore_punctuation_string()),
            ignore_punctuation,
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().collation_string()),
            collation,
        );
        create_data_property_for_options_bool(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().numeric_string()),
            numeric,
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().case_first_string()),
            case_first,
        );
        options
    }
}

pub unsafe fn to_case_first(str_: Ptr<i8>) -> CaseFirst {
    if strcmp(str_.raw(), c"upper".as_ptr()) == 0 {
        return CaseFirst::Upper;
    }
    if strcmp(str_.raw(), c"lower".as_ptr()) == 0 {
        return CaseFirst::Lower;
    }
    if strcmp(str_.raw(), c"false".as_ptr()) == 0 {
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

pub unsafe fn set_numeric_option(icu_collator: Ptr<Collator>, numeric: bool) {
    rt::dcheck!(!icu_collator.is_null());
    let mut status = U_ZERO_ERROR;
    ((*icu_collator.cast::<Ptr<CollatorVtable>>()).set_attribute)(
        icu_collator.raw(),
        UCOL_NUMERIC_COLLATION,
        if numeric { UCOL_ON } else { UCOL_OFF },
        status.p().raw(),
    );
    rt::dcheck!(u_success(status) != 0);
}

pub unsafe fn set_case_first_option(icu_collator: Ptr<Collator>, case_first: CaseFirst) {
    rt::dcheck!(!icu_collator.is_null());
    let mut status = U_ZERO_ERROR;
    ((*icu_collator.cast::<Ptr<CollatorVtable>>()).set_attribute)(
        icu_collator.raw(),
        UCOL_CASE_FIRST,
        to_u_col_attribute_value(case_first),
        status.p().raw(),
    );
    rt::dcheck!(u_success(status) != 0);
}

impl JSCollator {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeHandle::<Self>::from_handle(Handle_2::<Self>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_3!(options.p(), coerce_options_to_object(isolate, options_obj, service));
        // 4. Let usage be ? GetOption(options, "usage", "string", « "sort",
        // "search" », "sort").
        let maybe_usage = get_string_option_string_view::<Usage>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().usage_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"sort"),
                string_view::of(c"search"),
            ])))),
            span::from_array(Ptr::to(&mut array::<Usage, 2> { __elems: [Usage::SORT, Usage::SEARCH] })),
            optional_2::from_value(Usage::SORT),
        );
        maybe_return!(maybe_usage, MaybeHandle::<Self>::new());
        let usage = maybe_usage.from_just();
        // 9. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 10. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeHandle::<Self>::new());
        let matcher = maybe_locale_matcher.from_just();
        // x. Let _collation_ be ? GetOption(_options_, *"collation"*, *"string"*,
        // *undefined*, *undefined*).
        let mut collation_str = <DirectHandle<String>>::new();
        let maybe_collation = get_string_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().collation_string()),
            service,
            collation_str.p(),
        );
        maybe_return!(maybe_collation, MaybeHandle::<Self>::new());
        // Unfortunately needs to be a std::string because of Intl::is_valid_collation
        rt::scoped!(string, collation_stdstr = string::new());
        // x. If _collation_ is not *undefined*, then
        if maybe_collation.from_just() {
            {
                rt::object!(string, t = collation_str.to_std_string());
                collation_stdstr.assign_move(t);
            }
            // 1. If _collation_ does not match the Unicode Locale Identifier `type`
            // nonterminal, throw a *range_error* exception.
            if !JSLocale::is38_alpha_num_list(collation_stdstr.to_basic_string_view()) {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_range_error_with_2_args_string_direct_handle_internalized_string(
                                MessageTemplate::Invalid,
                                isolate.factory().collation_string(),
                                collation_str,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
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
            DirectHandle::from_handle_internalized_string(isolate.factory().numeric_string()),
            service,
            numeric.p(),
        );
        maybe_return!(found_numeric, MaybeHandle::<Self>::new());
        // 14. Let caseFirst be ? GetOption(options, "caseFirst", "string",
        //     « "upper", "lower", "false" », undefined).
        let maybe_case_first = get_case_first(isolate, options, service);
        maybe_return!(maybe_case_first, MaybeHandle::<Self>::new());
        let case_first = maybe_case_first.from_just();
        // The relevant unicode extensions accepted by Collator as specified here:
        // https://tc39.es/ecma402/#sec-intl-collator-internal-slots
        //
        // 16. Let relevantExtensionKeys be %Collator%.[[RelevantExtensionKeys]].

        // 17. Let r be ResolveLocale(%Collator%.[[AvailableLocales]],
        // requestedLocales, opt, %Collator%.[[RelevantExtensionKeys]],
        // localeData).
        rt::object!(r = ResolvedLocale::construct());
        if {
            let a = Self::get_available_locales();
            rt::scoped!(
                [string; 3],
                t = [
                    string::with_value(c"co".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"kn".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"kf".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            rt::object!(
                t_3 = SetStringString::construct_with_il_string(
                    initializer_list::<string>::of(t.p().raw()),
                    rt::zeroed!(less<string>)
                )
            );
            rt::object!(
                Maybe<ResolvedLocale>,
                t_2 = Intl::resolve_locale(isolate, a, requested_locales.p(), matcher, t_3)
            );
            !t_2.to_resolved_locale(r)
        } {
            throw_new_error_2!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        // 18. Set collator.[[Locale]] to r.[[locale]].
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        rt::dcheck!(icu_locale.is_bogus() == 0);
        // 19. Let collation be r.[[co]].
        let mut status = U_ZERO_ERROR;
        if maybe_collation.from_just() {
            let co_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"co\0")));
            if ne(co_extension_it, r.extensions.end_mut_2())
                && !eq(co_extension_it.second.p(), collation_stdstr.p())
                && Intl::is_valid_collation(icu_locale, collation_stdstr.p())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"co".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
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
        construct_copy(data_locale.raw(), icu_locale.raw());
        let _data_locale = rt::guard(data_locale);
        if matches!(usage, Usage::SEARCH) {
            let mut set_status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                data_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"co".as_ptr());
                    *v
                }),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"search".as_ptr());
                    *v
                }),
                set_status.p().raw(),
            );
            rt::dcheck!(u_success(set_status) != 0);
        } else if maybe_collation.from_just() && Intl::is_valid_collation(icu_locale, collation_stdstr.p()) {
            set_unicode_keyword_value(
                data_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"co".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_string(collation_stdstr.p())),
                status.p().raw(),
            );
            if map::eq(r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"co\0"))), r.extensions.end_mut_2())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"co".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_string(collation_stdstr.p())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        }
        // 20. If collation is null, let collation be "default".
        // 21. Set collator.[[Collation]] to collation.
        //
        // We don't store the collation value as per the above two steps
        // here. The collation value can be looked up from icu::Collator on
        // demand, as part of Intl.Collator.prototype.resolvedOptions.

        rt::scoped!(unique_ptr<Collator, default_delete<Collator>>, icu_collator = unique_ptr::<Collator, default_delete<Collator>>::with_ptr(Ptr::new(create_instance_2(data_locale.raw(), status.p().raw()))));
        if u_failure(status) != 0 || eq_unique_ptr(icu_collator, Ptr::null()) {
            status = U_ZERO_ERROR;
            // Remove extensions and try again.
            rt::local!(no_extension_locale, Locale);
            construct_with_language(
                no_extension_locale.raw(),
                get_base_name(data_locale.raw()),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            let _no_extension_locale = rt::guard(no_extension_locale);
            icu_collator
                .reset::<(), (), (), ()>(Ptr::new(create_instance_2(no_extension_locale.raw(), status.p().raw())));
            if u_failure(status) != 0 || eq_unique_ptr(icu_collator, Ptr::null()) {
                throw_new_error_2!(isolate, new_range_error(MessageTemplate::IcuError));
            }
        }
        rt::dcheck!(u_success(status) != 0);
        rt::local!(collator_locale, Locale);
        let object = icu_collator.arrow();
        ((*object.cast::<Ptr<CollatorVtable>>()).get_locale)(
            collator_locale.raw(),
            object.raw(),
            ULOC_VALID_LOCALE,
            status.p().raw(),
        );
        let _collator_locale = rt::guard(collator_locale);
        // 22. If relevantExtensionKeys contains "kn", then
        //     a. Set collator.[[Numeric]] to ! SameValue(r.[[kn]], "true").
        //
        // If the numeric value is passed in through the options object,
        // then we use it. Otherwise, we check if the numeric value is
        // passed in through the unicode extensions.
        status = U_ZERO_ERROR;
        let kn_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"kn\0")));
        if found_numeric.from_just() {
            set_numeric_option(icu_collator.get(), numeric);
            if ne(kn_extension_it, r.extensions.end_mut_2())
                && eq_str(kn_extension_it.second.p(), c"false".p()) == numeric
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"kn".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        } else if ne(kn_extension_it, r.extensions.end_mut_2()) {
            set_numeric_option(icu_collator.get(), eq_str(kn_extension_it.second.p(), c"true".p()));
        }
        // 23. If relevantExtensionKeys contains "kf", then
        //     a. Set collator.[[CaseFirst]] to r.[[kf]].
        //
        // If the caseFirst value is passed in through the options object,
        // then we use it. Otherwise, we check if the caseFirst value is
        // passed in through the unicode extensions.
        let kf_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"kf\0")));
        if !matches!(case_first, CaseFirst::Undefined) {
            set_case_first_option(icu_collator.get(), case_first);
            if ne(kf_extension_it, r.extensions.end_mut_2())
                && case_first != to_case_first(kf_extension_it.second.c_str())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"kf".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        } else if ne(kf_extension_it, r.extensions.end_mut_2()) {
            set_case_first_option(icu_collator.get(), to_case_first(kf_extension_it.second.c_str()));
        }
        // Normalization is always on, by the spec. We are free to optimize
        // if the strings are already normalized (but we don't have a way to tell
        // that right now).
        status = U_ZERO_ERROR;
        let object_2 = icu_collator.arrow();
        ((*object_2.cast::<Ptr<CollatorVtable>>()).set_attribute)(
            object_2.raw(),
            UCOL_NORMALIZATION_MODE,
            UCOL_ON,
            status.p().raw(),
        );
        rt::dcheck!(u_success(status) != 0);
        // 24. Let sensitivity be ? GetOption(options, "sensitivity",
        // "string", « "base", "accent", "case", "variant" », undefined).
        let maybe_sensitivity = get_string_option_string_view::<Sensitivity>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().sensitivity_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                string_view::of(c"base"),
                string_view::of(c"accent"),
                string_view::of(c"case"),
                string_view::of(c"variant"),
            ])))),
            span::from_array(Ptr::to(&mut array::<Sensitivity, 4> {
                __elems: [Sensitivity::Base, Sensitivity::Accent, Sensitivity::Case, Sensitivity::Variant],
            })),
            optional_2::from_value(Sensitivity::Undefined),
        );
        maybe_return!(maybe_sensitivity, MaybeHandle::<Self>::new());
        let mut sensitivity = maybe_sensitivity.from_just();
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
                ((*object_3.cast::<Ptr<CollatorVtable>>()).set_strength)(object_3.raw(), Collator::PRIMARY);
            }
            Sensitivity::Accent => {
                let object_3 = icu_collator.arrow();
                ((*object_3.cast::<Ptr<CollatorVtable>>()).set_strength)(object_3.raw(), Collator::SECONDARY);
            }
            Sensitivity::Case => {
                let object_3 = icu_collator.arrow();
                ((*object_3.cast::<Ptr<CollatorVtable>>()).set_strength)(object_3.raw(), Collator::PRIMARY);
                status = U_ZERO_ERROR;
                let object_4 = icu_collator.arrow();
                ((*object_4.cast::<Ptr<CollatorVtable>>()).set_attribute)(
                    object_4.raw(),
                    UCOL_CASE_LEVEL,
                    UCOL_ON,
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
            Sensitivity::Variant => {
                let object_3 = icu_collator.arrow();
                ((*object_3.cast::<Ptr<CollatorVtable>>()).set_strength)(object_3.raw(), Collator::TERTIARY);
            }
            Sensitivity::Undefined => {}
        }
        // 27.Let ignorePunctuation be ? GetOption(options,
        // "ignorePunctuation", "boolean", undefined, false).
        let mut ignore_punctuation = false;
        let found_ignore_punctuation = get_bool_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().ignore_punctuation_string()),
            service,
            ignore_punctuation.p(),
        );
        maybe_return!(found_ignore_punctuation, MaybeHandle::<Self>::new());
        // 28. Set collator.[[IgnorePunctuation]] to ignorePunctuation.

        // Note: The following implementation does not strictly follow the spec text
        // due to https://github.com/tc39/ecma402/issues/832
        // If the ignorePunctuation is not defined, instead of fall back
        // to default false, we just depend on ICU to default based on the
        // built in locale collation rule, which in "th" locale that is true
        // but false on other locales.
        if found_ignore_punctuation.from_just() {
            status = U_ZERO_ERROR;
            let object_3 = icu_collator.arrow();
            ((*object_3.cast::<Ptr<CollatorVtable>>()).set_attribute)(
                object_3.raw(),
                UCOL_ALTERNATE_HANDLING,
                if ignore_punctuation { UCOL_SHIFTED } else { UCOL_NON_IGNORABLE },
                status.p().raw(),
            );
            rt::dcheck!(u_success(status) != 0);
        }
        let managed_collator =
            Managed::<Collator>::from(isolate, 0, shared_ptr::from_unique_ptr(icu_collator.p()), AllocationType::Young);
        rt::object!(Maybe<string>, maybe_locale_str = Intl::to_language_tag(icu_locale));
        if maybe_locale_str.is_empty_2() {
            return MaybeHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, string);
            <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(
                    ({
                        maybe_locale_str.from_just_string_basic_string(t.p());
                        t.live()
                    })
                    .c_str(),
                    AllocationType::Young,
                ),
            )
        };
        // Now all properties are ready, so we can allocate the result object.
        let collator =
            cast::<Self, JSObject, _, Handle_2<Self>>(isolate.factory().new_fast_or_slow_js_object_from_map(map));
        collator.set_icu_collator(managed_collator.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        collator.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 29. Return collator.
        MaybeHandle::from_handle(collator)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollatorAvailableLocales {
    pub vptr: Ptr<rt::Table>,
    pub set: SetStringString,
}

impl CollatorAvailableLocales {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(COLLATOR_AVAILABLE_LOCALES_VTABLE));
        self.set.construct();
        let mut num_locales: i32 = 0;
        let icu_available_locales = Ptr::new(get_available_locales(num_locales.p().raw()));
        rt::scoped!(vector<string, allocator<string>>, locales = vector::<string, allocator<string>>::new());
        locales.reserve(num_locales as usize);
        let mut i: i32 = 0;
        while i < num_locales {
            {
                rt::object!(Maybe<string>, t = Intl::to_language_tag(icu_available_locales.offset(i as isize)));
                rt::object!(string, t_2 = t.from_just_move_string());
                locales.push_back(t_2);
            }
            i += 1;
        }
        rt::object!(SetStringString, t = Intl::build_locale_set(locales.p(), c"icudt78l-coll".p(), Ptr::null()));
        self.set.assign_move(t);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COLLATOR_AVAILABLE_LOCALES_VTABLE));
        self.set.destroy_3();
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<SetStringString> { self.set.p() }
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
        type_info: ptr::null(),
        slots: CollatorAvailableLocalesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl JSCollator {
    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { AVAILABLE_LOCALES.p().pointer::<32>().get() }
}

pub static AVAILABLE_LOCALES: rt::Global<
    LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>>,
> = rt::Global::zeroed();
