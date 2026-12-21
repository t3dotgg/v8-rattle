// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-locale-inl.h, src/objects/js-locale.cc, src/objects/js-locale.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    add_likely_subtags, assign, assign_move, build_mut, canonicalize, clone, construct_2, construct_copy,
    construct_from_str, construct_with_language, create_from_name, create_instance, create_instance_3,
    create_time_zone_id_enumeration, get_base_name, get_country, get_default_hour_cycle, get_first_day_of_week,
    get_keyword_values_for_locale, get_keyword_values_for_locale_2, get_language, get_name, get_script, get_variant,
    is_right_to_left, minimize_subtags, set_language, set_language_tag, set_locale, set_region, set_script,
    set_unicode_locale_keyword, set_variant, strcmp, uloc_to_legacy_key_78, uloc_to_legacy_type_78,
    uloc_to_unicode_locale_type_78,
};
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing};
use crate::lib::algorithm::{transform_i8, transform_i8_2};
use crate::lib::array::array;
use crate::lib::ctype::{tolower, toupper};
use crate::lib::functional::{__policy_storage, function_2, function_5};
use crate::lib::memory::{allocator, default_delete, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    U_ILLEGAL_ARGUMENT_ERROR, U_ZERO_ERROR, u_failure, u_success,
};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, CalendarVtable, EDaysOfWeek};
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_SUNDAY, UCAL_WEEKDAY, UCAL_ZONE_TYPE_CANONICAL, UCalendarDaysOfWeek,
};
use crate::lib::third_party::icu::source::i18n::unicode::udat::{
    UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24,
};
use crate::lib::vector::vector;
use crate::src::base::bounds::{is_in_range_i8, is_in_range_usize};
use crate::src::base::logging::{check, check_le};
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::option_utils::{get_bool_option, get_string_option, get_string_option_2_string_views};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::TaggedMember;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLocale {
    pub base: JSObject,
    pub icu_locale: TaggedMember<Foreign>,
}

rt::derives!(JSLocale, base: JSObject);

impl JSLocale {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn icu_locale(&self) -> Tagged<Managed<Locale>> {
        cast::<Managed<Locale>, Foreign, _, _>(self.icu_locale.load())
    }

    #[inline]
    pub unsafe fn set_icu_locale(&self, value: Tagged<Managed<Locale>>, mode: WriteBarrierMode) {
        self.icu_locale.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionData {
    pub object_key: rt::MemberFn,
    pub key: Ptr<i8>,
    pub possible_values: span<string_view>,
    pub is_bool_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueAndType {
    pub value: Ptr<i8>,
    pub type_: Ptr<i8>,
}

/// Inserts tags from options into locale string.
pub unsafe fn insert_options_into_locale(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    builder: Ptr<LocaleBuilder>,
) -> Maybe<bool> {
    rt::dcheck!(!isolate.is_null());
    let empty_values = span::<string_view>::new();
    let option_to_unicode_tag_map = array::<OptionData, 7> {
        __elems: [
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::calendar_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"ca".p(),
                possible_values: span::from_span(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::collation_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"co".p(),
                possible_values: span::from_span(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::first_day_of_week_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"fw".p(),
                possible_values: span::from_span(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::hour_cycle_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"hc".p(),
                possible_values: span::from_array::<4>(HOUR_CYCLE_VALUES.p()),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::case_first_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"kf".p(),
                possible_values: span::from_array::<3>(CASE_FIRST_VALUES.p()),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::numeric_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"kn".p(),
                possible_values: span::from_span(empty_values),
                is_bool_value: true,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::numbering_system_string_plain
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle_2<InternalizedString>,
                ),
                key: c"nu".p(),
                possible_values: span::from_span(empty_values),
                is_bool_value: false,
            },
        ],
    };
    // TODO(cira): Pass in values as per the spec to make this to be
    // spec compliant.

    for option_to_bcp47 in rt::each(option_to_unicode_tag_map.begin().__i, option_to_unicode_tag_map.end().__i) {
        let mut value_bool = false;
        let object = isolate.factory();
        let name =
            <DirectHandle<String>>::from_handle_internalized_string(option_to_bcp47.object_key.get::<unsafe fn(
                *mut Factory,
            )
                -> Handle_2<
                InternalizedString,
            >, _>(object)(
                option_to_bcp47.object_key.adjust(object).raw()
            ));
        let mut found = false;
        let mut value_str = string_view::new();
        rt::scoped!(string, owned = string::new());
        if option_to_bcp47.is_bool_value {
            if !get_bool_option(isolate, options, name, c"locale".p(), value_bool.p()).to(found.p()) {
                return Maybe::<bool>::new_bool();
            }
        } else if option_to_bcp47.possible_values.empty() {
            // We just wish to fetch the string
            let mut output = <DirectHandle<String>>::new();
            if !get_string_option(isolate, options, name, c"locale".p(), output.p()).to(found.p()) {
                return Maybe::<bool>::new_bool();
            }
            if found {
                {
                    rt::object!(string, t = output.to_std_string());
                    owned.assign_move(t);
                }
                value_str = owned.to_basic_string_view();
            }
        } else {
            // The string is expected to be in a particular set.
            if !get_string_option_2_string_views(
                isolate,
                options,
                name,
                c"locale".p(),
                option_to_bcp47.possible_values,
                option_to_bcp47.possible_values,
                optional_3::from_value(string_view::new()),
            )
            .to_ptr(value_str.p())
            {
                rt::dcheck!(isolate.has_exception());
                return Maybe::<bool>::new_bool();
            }
            if !value_str.empty() {
                found = true;
            }
        }
        // TODO(cira): Use fallback value if value is not found to make
        // this spec compliant.
        if !found {
            continue;
        }
        let mut type_ = value_str.data();
        if strcmp(option_to_bcp47.key.raw(), c"fw".as_ptr()) == 0 {
            for value_to_type in
                rt::each(FIRST_DAY_VALUES_AND_TYPES.p().begin().__i, FIRST_DAY_VALUES_AND_TYPES.p().end().__i)
            {
                if strcmp(type_.raw(), value_to_type.value.raw()) == 0 {
                    type_ = value_to_type.type_;
                    break;
                }
            }
        } else if option_to_bcp47.is_bool_value {
            type_ = if value_bool { c"true".p() } else { c"false".p() };
        }
        rt::dcheck!(!type_.is_null());
        // Overwrite existing, or insert new key-value to the locale string.
        if Ptr::new(uloc_to_legacy_type_78(uloc_to_legacy_key_78(option_to_bcp47.key.raw()), type_.raw())).is_null() {
            return just(false);
        }
        set_unicode_locale_keyword(
            builder.raw(),
            rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                rt::local!(v, StringPiece);
                construct_from_str(v.raw(), option_to_bcp47.key.raw());
                *v
            }),
            rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                rt::local!(v, StringPiece);
                construct_from_str(v.raw(), type_.raw());
                *v
            }),
        );
    }
    just(true)
}

pub static HOUR_CYCLE_VALUES: rt::Const<array<string_view, 4>> = rt::Const::new(array::<string_view, 4> {
    __elems: [string_view::of(c"h11"), string_view::of(c"h12"), string_view::of(c"h23"), string_view::of(c"h24")],
});

pub static CASE_FIRST_VALUES: rt::Const<array<string_view, 3>> = rt::Const::new(array::<string_view, 3> {
    __elems: [string_view::of(c"upper"), string_view::of(c"lower"), string_view::of(c"false")],
});

pub static FIRST_DAY_VALUES_AND_TYPES: rt::Const<array<ValueAndType, 8>> = rt::Const::new(array::<ValueAndType, 8> {
    __elems: [
        ValueAndType { value: Ptr::new(c"0".as_ptr()), type_: Ptr::new(c"sun".as_ptr()) },
        ValueAndType { value: Ptr::new(c"1".as_ptr()), type_: Ptr::new(c"mon".as_ptr()) },
        ValueAndType { value: Ptr::new(c"2".as_ptr()), type_: Ptr::new(c"tue".as_ptr()) },
        ValueAndType { value: Ptr::new(c"3".as_ptr()), type_: Ptr::new(c"wed".as_ptr()) },
        ValueAndType { value: Ptr::new(c"4".as_ptr()), type_: Ptr::new(c"thu".as_ptr()) },
        ValueAndType { value: Ptr::new(c"5".as_ptr()), type_: Ptr::new(c"fri".as_ptr()) },
        ValueAndType { value: Ptr::new(c"6".as_ptr()), type_: Ptr::new(c"sat".as_ptr()) },
        ValueAndType { value: Ptr::new(c"7".as_ptr()), type_: Ptr::new(c"sun".as_ptr()) },
    ],
});

pub unsafe fn unicode_keyword_value(
    isolate: Ptr<Isolate>,
    locale: DirectHandle<JSLocale>,
    key: Ptr<i8>,
) -> DirectHandle<Object, Handle<Object>> {
    rt::scoped!(ManagedPtr<Locale>, icu_locale = locale.icu_locale().ptr_locale());
    let mut status = U_ZERO_ERROR;
    rt::object!(string, mut value = icu_locale.arrow().get_unicode_keyword_value({
        rt::local!(v, StringPiece);
        construct_from_str(v.raw(), key.raw());
        *v
    }, status.p()));
    if status == U_ILLEGAL_ARGUMENT_ERROR || value.empty() {
        return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
    }
    if eq_str(value.p(), c"yes".p()) {
        value.assign_str_2(c"true".p());
    }
    if eq_str(value.p(), c"true".p()) && strcmp(key.raw(), c"kf".as_ptr()) == 0 {
        return DirectHandle::from_handle_string(
            isolate
                .factory()
                .new_string_from_static_chars::<1>(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), AllocationType::Young),
        );
    }
    DirectHandle::from_handle_string(
        isolate.factory().new_string_from_ascii_checked(value.c_str(), AllocationType::Young),
    )
}

pub unsafe fn is_check_range(
    str_: string_view,
    min: usize,
    max: usize,
    range_check_func: Option<unsafe fn(i8) -> bool>,
) -> bool {
    if !is_in_range_usize(str_.length(), min, max) {
        return false;
    }
    for i in 0..str_.length() {
        if !rt::known(range_check_func)(*str_.index(i)) {
            return false;
        }
    }
    true
}

pub unsafe fn is_alpha(str_: string_view, min: usize, max: usize) -> bool {
    is_check_range(
        str_,
        min,
        max,
        Some(|c: i8| is_in_range_i8(c, b'a' as i8, b'z' as i8) || is_in_range_i8(c, b'A' as i8, b'Z' as i8)),
    )
}

pub unsafe fn is_digit(str_: string_view, min: usize, max: usize) -> bool {
    is_check_range(str_, min, max, Some(|c: i8| is_in_range_i8(c, b'0' as i8, b'9' as i8)))
}

pub unsafe fn is_alphanum(str_: string_view, min: usize, max: usize) -> bool {
    is_check_range(
        str_,
        min,
        max,
        Some(|c: i8| {
            is_in_range_i8(c, b'a' as i8, b'z' as i8)
                || is_in_range_i8(c, b'A' as i8, b'Z' as i8)
                || is_in_range_i8(c, b'0' as i8, b'9' as i8)
        }),
    )
}

pub unsafe fn is_unicode_language_subtag(value: string_view) -> bool {
    // unicode_language_subtag = alpha{2,3} | alpha{5,8};
    is_alpha(value, 2, 3) || is_alpha(value, 5, 8)
}

pub unsafe fn is_unicode_script_subtag(value: string_view) -> bool {
    // unicode_script_subtag = alpha{4} ;
    is_alpha(value, 4, 4)
}

pub unsafe fn is_unicode_region_subtag(value: string_view) -> bool {
    // unicode_region_subtag = (alpha{2} | digit{3});
    is_alpha(value, 2, 2) || is_digit(value, 3, 3)
}

pub unsafe fn is_digit_alphanum3(value: string_view) -> bool {
    value.length() == 4
        && is_in_range_i8(*value.index(0), b'0' as i8, b'9' as i8)
        && is_alphanum(value.substr_i8(1, usize::MAX), 3, 3)
}

pub unsafe fn is_unicode_variant_subtag(value: string_view) -> bool {
    // unicode_variant_subtag = (alphanum{5,8} | digit alphanum{3}) ;
    is_alphanum(value, 5, 8) || is_digit_alphanum3(value)
}

pub unsafe fn is_extension_singleton(value: string_view) -> bool { is_alphanum(value, 1, 1) }

pub unsafe fn weekday_from_e_days_of_week(e_days_of_week: EDaysOfWeek) -> i32 {
    if e_days_of_week == Calendar::SUNDAY { 7 } else { (e_days_of_week as i32).wrapping_sub(1) }
}

impl JSLocale {
    /// Help function to check well-formed
    /// "(3*8alphanum) *("-" (3*8alphanum)) sequence" sequence
    /// Implemented as iteration instead of recursion to avoid stack overflow for
    /// very long input strings.
    pub unsafe fn is38_alpha_num_list(in_: string_view) -> bool {
        let mut value = in_;
        loop {
            let found_dash = value.find_i8(b'-' as i8, 0);
            if found_dash == usize::MAX {
                return is_alphanum(value, 3, 8);
            }
            if !is_alphanum(value.substr_i8(0, found_dash), 3, 8) {
                return false;
            }
            value = value.substr_i8(found_dash.wrapping_add(1), usize::MAX);
        }
    }

    /// Help function to check well-formed "3alpha"
    pub unsafe fn is3_alpha(value: string_view) -> bool { is_alpha(value, 3, 3) }

    /// Help function to validate locale by other Intl objects.
    /// TODO(ftang) Replace the following check w/ icu::LocaleBuilder
    /// once ICU64 land in March 2019.
    pub unsafe fn starts_with_unicode_language_id(value: string_view) -> bool {
        // unicode_language_id =
        // unicode_language_subtag (sep unicode_script_subtag)?
        //   (sep unicode_region_subtag)? (sep unicode_variant_subtag)* ;
        if value.empty() {
            return false;
        }
        rt::scoped!(vector<string_view, allocator<string_view>>, tokens = vector::<string_view, allocator<string_view>>::new());
        let mut token_start: usize = 0;
        let mut token_end: usize = 0;
        while token_end < value.size() {
            if *value.index(token_end) as u8 == b'-' {
                tokens.emplace_back_with_2_args_3(value.index(token_start), token_end.wrapping_sub(token_start));
                token_start = token_end + 1;
            }
            token_end += 1;
        }
        if token_start != token_end {
            tokens.emplace_back_with_2_args_3(value.index(token_start), token_end.wrapping_sub(token_start));
        }
        // DCHECK(!tokens.empty());
        // length >= 1
        if !is_unicode_language_subtag(*tokens.index_mut(0)) {
            return false;
        }
        if tokens.size() == 1 {
            return true;
        }
        // length >= 2
        if is_extension_singleton(*tokens.index_mut(1)) {
            return true;
        }
        let mut index: usize = 1;
        if is_unicode_script_subtag(*tokens.index_mut(index)) {
            index = index.wrapping_add(1);
            if index == tokens.size() {
                return true;
            }
        }
        if is_unicode_region_subtag(*tokens.index_mut(index)) {
            index = index.wrapping_add(1);
        }
        while index < tokens.size() {
            if is_extension_singleton(*tokens.index_mut(index)) {
                return true;
            }
            if !is_unicode_variant_subtag(*tokens.index_mut(index)) {
                return false;
            }
            index += 1;
        }
        true
    }
}

/// Return false if variants contain duplicate elements, invalid delimiters, or
/// exceed ICU's maximum variants length (MAX_VARIANTS_LENGTH = 179 in uloc.cpp).
/// TODO(olivf, 557076207): Remove once mitigated upstream.
pub unsafe fn is_valid_variants(variants: string_view) -> bool {
    let max_variants_length: usize = 179;
    if variants.empty() || variants.length() > max_variants_length {
        return false;
    }
    // The length of one unicode_variant_subtag is between 4-8. To have
    // duplicate or multiple subtags, the length of the variants need to be >=
    // 4+1+4 = 9.
    if variants.length() >= 9 {
        rt::object!(set = SetStringString::construct());
        let mut start: usize = 0;
        let mut i: usize = 0;
        while i <= variants.length() {
            if i == variants.length() || *variants.index(i) as u8 == b'-' {
                rt::scoped!(
                    string,
                    subtag = string::with_string_view(
                        variants.substr_i8(start, i.wrapping_sub(start)),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                transform_i8_2(subtag.begin_mut(), subtag.end_mut(), subtag.begin_mut(), |c: u8| {
                    tolower(c as i32) as i8
                });
                if !set.insert_copy_3(subtag.p()).second {
                    return false;
                }
                start = i.wrapping_add(1);
            } else if *variants.index(i) as u8 == b'_' {
                return false;
            }
            i = i.wrapping_add(1);
        }
    }
    true
}

pub unsafe fn apply_options_to_tag(
    isolate: Ptr<Isolate>,
    tag: DirectHandle<String>,
    options: DirectHandle<JSReceiver>,
    builder: Ptr<LocaleBuilder>,
) -> Maybe<bool> {
    if tag.length() == 0 {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_range_error(MessageTemplate::LocaleNotEmpty).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    rt::object!(string, bcp47_tag = tag.to_std_string());
    set_language_tag(builder.raw(), rt::same_bytes(StringPiece::from_string(bcp47_tag)));
    // DCHECK(!bcp47_tag.empty());
    // 2. If IsStructurallyValidLanguageTag(tag) is false, throw a RangeError
    // exception.
    if !JSLocale::starts_with_unicode_language_id(string_view::from_value(bcp47_tag.c_str())) {
        return just(false);
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(canonicalized, Locale);
    build_mut(canonicalized.raw(), builder.raw(), status.p().raw());
    let _canonicalized = rt::guard(canonicalized);
    canonicalize(canonicalized.raw(), status.p().raw());
    if u_failure(status) != 0 {
        return just(false);
    }
    set_locale(builder.raw(), canonicalized.raw());
    // 3. Let language be ? GetOption(options, "language", "string", undefined,
    // undefined).
    let mut language_str = <DirectHandle<String>>::new();
    let maybe_language = get_string_option(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().language_string()),
        c"ApplyOptionsToTag".p(),
        language_str.p(),
    );
    maybe_return!(maybe_language, nothing::<bool>());
    // 4. If language is not undefined, then
    if maybe_language.from_just() {
        rt::object!(string, language_stdstr = language_str.to_std_string());
        set_language(builder.raw(), rt::same_bytes(StringPiece::from_string(language_stdstr)));
        {
            rt::temp!(t, Locale);
            build_mut(t.p().raw(), builder.raw(), status.p().raw());
            t.live();
        }
        // a. If language does not match the unicode_language_subtag production,
        //    throw a range_error exception.
        if u_failure(status) != 0 || language_stdstr.empty() || is_alpha(language_stdstr.to_basic_string_view(), 4, 4) {
            return just(false);
        }
    }
    // 5. Let script be ? GetOption(options, "script", "string", undefined,
    // undefined).
    let mut script_str = <DirectHandle<String>>::new();
    let maybe_script = get_string_option(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().script_string_2()),
        c"ApplyOptionsToTag".p(),
        script_str.p(),
    );
    maybe_return!(maybe_script, nothing::<bool>());
    // 6. If script is not undefined, then
    if maybe_script.from_just() {
        rt::object!(string, script_stdstr = script_str.to_std_string());
        set_script(builder.raw(), rt::same_bytes(StringPiece::from_string(script_stdstr)));
        {
            rt::temp!(t, Locale);
            build_mut(t.p().raw(), builder.raw(), status.p().raw());
            t.live();
        }
        // a. If script does not match the unicode_script_subtag production, throw
        //    a range_error exception.
        if u_failure(status) != 0 || script_stdstr.empty() {
            return just(false);
        }
    }
    // 7. Let region be ? GetOption(options, "region", "string", undefined,
    // undefined).
    let mut region_str = <DirectHandle<String>>::new();
    let maybe_region = get_string_option(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().region_string()),
        c"ApplyOptionsToTag".p(),
        region_str.p(),
    );
    maybe_return!(maybe_region, nothing::<bool>());
    // 8. If region is not undefined, then
    if maybe_region.from_just() {
        rt::object!(string, region_stdstr = region_str.to_std_string());
        // a. If region does not match the region production, throw a RangeError
        // exception.
        set_region(builder.raw(), rt::same_bytes(StringPiece::from_string(region_stdstr)));
        {
            rt::temp!(t, Locale);
            build_mut(t.p().raw(), builder.raw(), status.p().raw());
            t.live();
        }
        if u_failure(status) != 0 || region_stdstr.empty() {
            return just(false);
        }
    }
    // 8. Let variants be ? GetOption(options, "variants", string, empty,
    // GetLocaleVariants(baseName)).
    let mut variants_str = <DirectHandle<String>>::new();
    let maybe_variants = get_string_option(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().variants_string()),
        c"ApplyOptionsToTag".p(),
        variants_str.p(),
    );
    maybe_return!(maybe_variants, nothing::<bool>());
    // 9. If variants is not undefined, then
    if maybe_variants.from_just() {
        // a. If variants is the empty String, throw a RangeError exception.
        // b. Let lowerVariants be the ASCII-lowercase of variants.
        rt::object!(string, variants_stdstr = variants_str.to_std_string());
        // e. If variantSubtags contains any duplicate elements, throw a
        // range_error exception.
        // Check is_valid_variants before builder->setVariant() so overlong variants
        // do not produce a bogus icu::Locale inside LocaleBuilder::build().
        if !is_valid_variants(variants_stdstr.to_basic_string_view()) {
            return just(false);
        }
        // c. Let variantSubtags be StringSplitToList(lowerVariants, "-").
        // d. For each element variant of variantSubtags, do
        // i. If variant cannot be matched by the unicode_variant_subtag Unicode
        // locale nonterminal, throw a range_error exception.
        set_variant(builder.raw(), rt::same_bytes(StringPiece::from_string(variants_stdstr)));
        rt::local!(built, Locale);
        build_mut(built.raw(), builder.raw(), status.p().raw());
        let _built = rt::guard(built);
        if u_failure(status) != 0 || built.is_bogus() != 0 {
            return just(false);
        }
    }
    // 9. Set tag to CanonicalizeLanguageTag(tag).
    // 10.  If language is not undefined,
    // a. Assert: tag matches the unicode_language_id production.
    // b. Set tag to tag with the substring corresponding to the
    //    unicode_language_subtag production replaced by the string language.
    // 11. If script is not undefined, then
    // a. If tag does not contain a unicode_script_subtag production, then
    //   i. Set tag to the concatenation of the unicode_language_subtag
    //      production of tag, "-", script, and the rest of tag.
    // b. Else,
    //   i. Set tag to tag with the substring corresponding to the
    //      unicode_script_subtag production replaced by the string script.
    // 12. If region is not undefined, then
    // a. If tag does not contain a unicode_region_subtag production, then
    //   i. Set tag to the concatenation of the unicode_language_subtag
    //      production of tag, the substring corresponding to the  "-"
    //      unicode_script_subtag production if present, "-", region, and
    //      the rest of tag.
    // b. Else,
    // i. Set tag to tag with the substring corresponding to the
    //    unicode_region_subtag production replaced by the string region.
    // 13.  Return CanonicalizeLanguageTag(tag).
    just(true)
}

impl JSLocale {
    /// Creates locale object with properties derived from input locale string
    /// and options.
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locale_str: DirectHandle<String>,
        options: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(builder, LocaleBuilder);
        construct_2(builder.raw());
        let _builder = rt::guard(builder);
        let maybe_apply = apply_options_to_tag(isolate, locale_str, options, builder);
        maybe_return!(maybe_apply, MaybeDirectHandle::<Self>::new());
        if !maybe_apply.from_just() {
            throw_new_error!(isolate, new_range_error(MessageTemplate::LocaleBadParameters));
        }
        let maybe_insert = insert_options_into_locale(isolate, options, builder);
        maybe_return!(maybe_insert, MaybeDirectHandle::<Self>::new());
        let mut status = U_ZERO_ERROR;
        rt::local!(icu_locale, Locale);
        build_mut(icu_locale.raw(), builder.raw(), status.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        canonicalize(icu_locale.raw(), status.p().raw());
        if !maybe_insert.from_just() || u_failure(status) != 0 || icu_locale.is_bogus() != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::LocaleBadParameters));
        }
        // 31. Set locale.[[Locale]] to r.[[locale]].
        let managed_locale = Managed::<Locale>::from(
            isolate,
            0,
            shared_ptr::with_ptr::<shared_ptr_shared_ptr_default_delete<Locale, Locale>>(Ptr::new(clone(
                icu_locale.raw(),
            ))),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let locale = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        locale.set_icu_locale(managed_locale.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeDirectHandle::from_direct_handle(locale)
    }
}

pub unsafe fn construct(isolate: Ptr<Isolate>, icu_locale: Ptr<Locale>) -> MaybeDirectHandle<JSLocale> {
    let managed_locale = Managed::<Locale>::from(
        isolate,
        0,
        shared_ptr::with_ptr::<shared_ptr_shared_ptr_default_delete<Locale, Locale>>(Ptr::new(clone(icu_locale.raw()))),
        AllocationType::Young,
    );
    let constructor = <DirectHandle<JSFunction>>::with_object(isolate.native_context().intl_locale_function(), isolate);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, constructor, DirectHandle::from_direct_handle_js_function(constructor))
        .to_direct_handle_direct_handle_ptr(map.p())
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let locale = <DirectHandle<JSLocale>>::from_handle(cast::<JSLocale, JSObject, _, Handle_2<JSLocale>>(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    locale.set_icu_locale(managed_locale.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    MaybeDirectHandle::from_direct_handle(locale)
}

impl JSLocale {
    pub unsafe fn maximize(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        // ICU has limitation on the length of the locale while addLikelySubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::local!(source, Locale);
        construct_copy(source.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _source = rt::guard(source);
        rt::local!(result, Locale);
        create_from_name(result.raw(), get_base_name(source.raw()));
        let _result = rt::guard(result);
        let mut status = U_ZERO_ERROR;
        add_likely_subtags(result.raw(), status.p().raw());
        if rt::strlen(Ptr::new(get_base_name(source.raw()))) != rt::strlen(Ptr::new(get_base_name(result.raw()))) {
            // Base name is changed
            if rt::strlen(Ptr::new(get_base_name(source.raw()))) != rt::strlen(Ptr::new(get_name(source.raw()))) {
                // the source has extensions, get the extensions from the source.
                rt::temp!(t, LocaleBuilder);
                construct_2(t.p().raw());
                rt::temp!(t_2, Locale);
                build_mut(
                    t_2.p().raw(),
                    set_variant(
                        set_script(
                            set_region(
                                set_language(
                                    set_locale(t.live().raw(), source.raw()),
                                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                                        rt::local!(v, StringPiece);
                                        construct_from_str(v.raw(), get_language(result.raw()));
                                        *v
                                    }),
                                ),
                                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                                    rt::local!(v, StringPiece);
                                    construct_from_str(v.raw(), get_country(result.raw()));
                                    *v
                                }),
                            ),
                            rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                                rt::local!(v, StringPiece);
                                construct_from_str(v.raw(), get_script(result.raw()));
                                *v
                            }),
                        ),
                        rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                            rt::local!(v, StringPiece);
                            construct_from_str(v.raw(), get_variant(result.raw()));
                            *v
                        }),
                    ),
                    status.p().raw(),
                );
                assign_move(result.raw(), t_2.live().raw());
            }
        } else {
            // Base name is not changed
            assign(result.raw(), source.raw());
        }
        if u_failure(status) != 0 || result.is_bogus() != 0 {
            // Due to https://unicode-org.atlassian.net/browse/ICU-21639
            // Valid but super long locale will fail. Just throw here for now.
            throw_new_error!(isolate, new_range_error(MessageTemplate::LocaleBadParameters));
        }
        construct(isolate, result)
    }

    pub unsafe fn minimize(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        // ICU has limitation on the length of the locale while minimizeSubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::local!(source, Locale);
        construct_copy(source.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _source = rt::guard(source);
        rt::local!(result, Locale);
        create_from_name(result.raw(), get_base_name(source.raw()));
        let _result = rt::guard(result);
        let mut status = U_ZERO_ERROR;
        minimize_subtags(result.raw(), status.p().raw());
        if strcmp(get_base_name(source.raw()), get_base_name(result.raw())) != 0 {
            // Base name is changed
            if rt::strlen(Ptr::new(get_base_name(source.raw()))) != rt::strlen(Ptr::new(get_name(source.raw()))) {
                // the source has extensions, get the extensions from the source.
                rt::temp!(t, LocaleBuilder);
                construct_2(t.p().raw());
                rt::temp!(t_2, Locale);
                build_mut(
                    t_2.p().raw(),
                    set_variant(
                        set_script(
                            set_region(
                                set_language(
                                    set_locale(t.live().raw(), source.raw()),
                                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                                        rt::local!(v, StringPiece);
                                        construct_from_str(v.raw(), get_language(result.raw()));
                                        *v
                                    }),
                                ),
                                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                                    rt::local!(v, StringPiece);
                                    construct_from_str(v.raw(), get_country(result.raw()));
                                    *v
                                }),
                            ),
                            rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                                rt::local!(v, StringPiece);
                                construct_from_str(v.raw(), get_script(result.raw()));
                                *v
                            }),
                        ),
                        rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                            rt::local!(v, StringPiece);
                            construct_from_str(v.raw(), get_variant(result.raw()));
                            *v
                        }),
                    ),
                    status.p().raw(),
                );
                assign_move(result.raw(), t_2.live().raw());
            }
        } else {
            // Base name is not changed
            assign(result.raw(), source.raw());
        }
        if u_failure(status) != 0 || result.is_bogus() != 0 {
            // Due to https://unicode-org.atlassian.net/browse/ICU-21639
            // Valid but super long locale will fail. Just throw here for now.
            throw_new_error!(isolate, new_range_error(MessageTemplate::LocaleBadParameters));
        }
        construct(isolate, result)
    }
}

pub unsafe fn get_keyword_values_from_locale_calendar(
    isolate: Ptr<Isolate>,
    key: Ptr<i8>,
    unicode_key: Ptr<i8>,
    locale: Ptr<Locale>,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    let mut status = U_ZERO_ERROR;
    rt::object!(string, mut ext = locale.get_unicode_keyword_value({
        rt::local!(v, StringPiece);
        construct_from_str(v.raw(), unicode_key.raw());
        *v
    }, status.p()));
    if !ext.empty() {
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let str_ = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(ext.c_str(), AllocationType::Young),
        );
        fixed_array.set_value(0, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        return MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keyword_values_for_locale(key.raw(), locale.raw(), commonly_used as i8, status.p().raw()))));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    rt::object!(
        function_5<*mut string, *const __policy_storage, *const i8>,
        t = function_5::<*mut string, *const __policy_storage, *const i8>::construct::<
            GetKeywordValuesFromLocaleClosure<Calendar>,
        >(GetKeywordValuesFromLocaleClosure::<Calendar> { unicode_key, _of: PhantomData })
    );
    let a = enumeration.get();
    rt::object!(function_2<*const i8>, t_2 = <function_2<*const i8>>::construct(removes));
    Intl::to_js_array(isolate, t, a, t_2, sort)
}

pub unsafe fn get_keyword_values_from_locale_collator(
    isolate: Ptr<Isolate>,
    key: Ptr<i8>,
    unicode_key: Ptr<i8>,
    locale: Ptr<Locale>,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    let mut status = U_ZERO_ERROR;
    rt::object!(string, mut ext = locale.get_unicode_keyword_value({
        rt::local!(v, StringPiece);
        construct_from_str(v.raw(), unicode_key.raw());
        *v
    }, status.p()));
    if !ext.empty() {
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let str_ = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(ext.c_str(), AllocationType::Young),
        );
        fixed_array.set_value(0, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        return MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_keyword_values_for_locale_2(key.raw(), locale.raw(), commonly_used as i8, status.p().raw()))));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    rt::object!(
        function_5<*mut string, *const __policy_storage, *const i8>,
        t = function_5::<*mut string, *const __policy_storage, *const i8>::construct::<
            GetKeywordValuesFromLocaleClosure<Collator>,
        >(GetKeywordValuesFromLocaleClosure::<Collator> { unicode_key, _of: PhantomData })
    );
    let a = enumeration.get();
    rt::object!(function_2<*const i8>, t_2 = <function_2<*const i8>>::construct(removes));
    Intl::to_js_array(isolate, t, a, t_2, sort)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeywordValuesFromLocaleClosure<T> {
    pub unicode_key: Ptr<i8>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> GetKeywordValuesFromLocaleClosure<T> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, value: Ptr<i8>) {
        *ret.m() = string::with_value(
            Ptr::new(uloc_to_unicode_locale_type_78(self.unicode_key.raw(), value.raw())),
            rt::zeroed!(allocator<i8>),
        );
    }
}

/// https://tc39.es/ecma402/#sec-canonicalunicodesubdivision
pub unsafe fn canonical_unicode_subdivision(ret: Ptr<string>, icu_locale: Ptr<Locale>, key: Ptr<i8>) {
    let mut status = U_ZERO_ERROR;
    // 1. Let subdivision be UnicodeExtensionValue(locale, key).
    rt::object!(string, mut subdivision = icu_locale.get_unicode_keyword_value({
        rt::local!(v, StringPiece);
        construct_from_str(v.raw(), key.raw());
        *v
    }, status.p()));
    // 2. If subdivision is ~empty~, return undefined.
    if u_failure(status) != 0 || subdivision.empty() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    // 3. If subdivision cannot be matched by the unicode_subdivision_id Unicode
    // locale nonterminal, return undefined.
    // unicode_subdivision_id = unicode_region_subtag unicode_subdivision_suffix
    // unicode_region_subtag = (alpha{2} | digit{3})
    // unicode_subdivision_suffix = alphanum{1,4}
    //
    // 4. Let region be the longest prefix of subdivision matched by the
    // unicode_region_subtag Unicode locale nonterminal.
    // Real examples: "gbeng" -> region "GB", "usca" -> region "US", "001abc" ->
    // region "001".
    let sub_view = subdivision.to_basic_string_view();
    let region: string_view = if sub_view.length() >= 4 && is_digit(sub_view.substr_i8(0, 3), 3, 3) {
        if !is_alphanum(sub_view.substr_i8(3, usize::MAX), 1, 4) {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        sub_view.substr_i8(0, 3)
    } else {
        if sub_view.length() < 3
            || !is_alpha(sub_view.substr_i8(0, 2), 2, 2)
            || !is_alphanum(sub_view.substr_i8(2, usize::MAX), 1, 4)
        {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        sub_view.substr_i8(0, 2)
    };
    // 5. Let regionLocale be the string-concatenation of "und-" and region.
    // 6. Set regionLocale to CanonicalizeUnicodeLocaleId(regionLocale).
    // 7. Return GetLocaleRegion(regionLocale).
    *ret.m() = string::with_string_view(region, rt::zeroed!(allocator<i8>));
    let _result = rt::guard(ret);
    transform_i8(ret.begin_mut(), ret.end_mut(), ret.begin_mut(), |c: u8| toupper(c as i32));
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionPreferenceRecord {
    pub region: string,
    pub region_override: string,
}

impl RegionPreferenceRecord {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.region_override.destroy();
        self.region.destroy();
    }
}

impl rt::Destroy for RegionPreferenceRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionPreferenceRecord) { RegionPreferenceRecord::destroy(&*this) }
}

/// https://tc39.es/ecma402/#sec-regionpreference
pub unsafe fn region_preference(ret: Ptr<RegionPreferenceRecord>, icu_locale: Ptr<Locale>) {
    // 1. Let region be GetLocaleRegion(locale).
    let country = Ptr::new(get_country(icu_locale.raw()));
    rt::scoped!(
        string,
        region = string::with_value(
            if !country.is_null() { country } else { Ptr::new(rt::EMPTY.as_ptr()) },
            rt::zeroed!(allocator<i8>)
        )
    );
    // 2. If region is undefined, then
    if region.empty() {
        // a. Set region to CanonicalUnicodeSubdivision(locale, "sd").
        {
            rt::object!(string, t = canonical_unicode_subdivision(icu_locale, c"sd".p()));
            region.assign_move(t);
        }
        // b. If region is undefined, then
        if region.empty() {
            // i. Let maximal be the result of the Add Likely Subtags algorithm
            // applied to locale. If an error is signaled, set maximal to locale.
            // ii. Set maximal to CanonicalizeUnicodeLocaleId(maximal).
            let mut status = U_ZERO_ERROR;
            rt::local!(maximal, Locale);
            construct_copy(maximal.raw(), icu_locale.raw());
            let _maximal = rt::guard(maximal);
            add_likely_subtags(maximal.raw(), status.p().raw());
            if u_failure(status) != 0 {
                assign(maximal.raw(), icu_locale.raw());
            }
            // iii. Set region to GetLocaleRegion(maximal).
            let max_country = Ptr::new(get_country(maximal.raw()));
            region.assign_str_2(if !max_country.is_null() { max_country } else { Ptr::new(rt::EMPTY.as_ptr()) });
            // iv. If region is undefined, then
            if region.empty() {
                // 1. Set region to "001".
                region.assign_str_2(c"001".p());
            }
        }
    }
    // 3. Let regionOverride be CanonicalUnicodeSubdivision(locale, "rg").
    rt::object!(string, region_override = canonical_unicode_subdivision(icu_locale, c"rg".p()));
    // 4. Return { [[Region]]: region, [[RegionOverride]]: regionOverride }.
    *ret.m() = RegionPreferenceRecord {
        region: string::new_copy(region.p()),
        region_override: string::new_copy(region_override),
    };
}

/// Applies region_preference(icu_locale) to construct an icu::Locale with the
/// preferred lookup region. Implements region resolution for:
/// - (CalendarsOfLocale) 2-3. Let preference be
/// region_preference(loc.[[Locale]]).
///   If preference.[[RegionOverride]] is not undefined, let preferredRegions be
///   « preference.[[RegionOverride]], preference.[[Region]] »; else ...
/// - (HourCyclesOfLocale) 2-3. Let preference be
/// region_preference(loc.[[Locale]]).
///   If preference.[[RegionOverride]] is not undefined, let preferredRegions be
///   « preference.[[RegionOverride]], preference.[[Region]] »; else ...
/// - (WeekInfoOfLocale) 1-5. Let preference be region_preference(loc.[[Locale]]).
///   Select lookupRegion based on regionOverride or region.
pub unsafe fn apply_region_preference(ret: Ptr<Locale>, icu_locale: Ptr<Locale>) {
    rt::object!(RegionPreferenceRecord, pref = region_preference(icu_locale));
    rt::scoped!(
        string,
        lookup_region =
            string::new_copy(if !pref.region_override.empty() { pref.region_override.p() } else { pref.region.p() })
    );
    let mut status = U_ZERO_ERROR;
    rt::local!(res, Locale);
    {
        rt::temp!(t, LocaleBuilder);
        construct_2(t.p().raw());
        build_mut(
            res.raw(),
            set_region(
                set_locale(t.live().raw(), icu_locale.raw()),
                rt::same_bytes(StringPiece::from_string(lookup_region.p())),
            ),
            status.p().raw(),
        );
    }
    let _res = rt::guard(res);
    construct_copy(ret.raw(), (if u_success(status) != 0 { res } else { icu_locale }).raw());
}

pub unsafe fn calendars_for_locale(
    isolate: Ptr<Isolate>,
    icu_locale: Ptr<Locale>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    get_keyword_values_from_locale_calendar(isolate, c"calendar".p(), c"ca".p(), icu_locale, None, commonly_used, sort)
}

impl JSLocale {
    pub unsafe fn get_calendars(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _icu_locale = rt::guard(icu_locale);
        rt::object!(Locale, t = apply_region_preference(icu_locale));
        calendars_for_locale(isolate, t, true, false)
    }
}

impl Intl {
    pub unsafe fn available_calendars(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSArray> {
        rt::local!(icu_locale, Locale);
        construct_with_language(icu_locale.raw(), c"und".as_ptr(), ptr::null(), ptr::null(), ptr::null());
        let _icu_locale = rt::guard(icu_locale);
        calendars_for_locale(isolate, icu_locale, false, true)
    }
}

impl JSLocale {
    pub unsafe fn get_collations(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _icu_locale = rt::guard(icu_locale);
        get_keyword_values_from_locale_collator(
            isolate,
            c"collations".p(),
            c"co".p(),
            icu_locale,
            Some(Intl::remove_collation_plain),
            true,
            true,
        )
    }

    pub unsafe fn get_hour_cycles(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        // Let preferred be loc.[[HourCycle]].
        // Let locale be loc.[[Locale]].
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _icu_locale = rt::guard(icu_locale);
        let factory = isolate.factory();
        // Assert: locale matches the unicode_locale_id production.

        // Let list be a List of 1 or more hour cycle identifiers, which must be
        // String values indicating either the 12-hour format ("h11", "h12") or the
        // 24-hour format ("h23", "h24"), sorted in descending preference of those in
        // common use in the locale for date and time formatting.

        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut status = U_ZERO_ERROR;
        rt::object!(string, mut ext = icu_locale.get_unicode_keyword_value({
            rt::local!(v, StringPiece);
            construct_from_str(v.raw(), c"hc".as_ptr());
            *v
        }, status.p()));
        if !ext.empty() {
            let str_ = <DirectHandle<String>>::from_handle(
                factory.new_string_from_ascii_checked(ext.c_str(), AllocationType::Young),
            );
            fixed_array.set_value(0, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
            return MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(fixed_array),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
        }
        status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>, generator = {
            rt::object!(Locale, t = apply_region_preference(icu_locale));
            unique_ptr::<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>::with_ptr(Ptr::new(create_instance_3(t.raw(), status.p().raw())))
        });
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let hc = get_default_hour_cycle(generator.arrow().raw(), status.p().raw());
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let mut hour_cycle = <DirectHandle<String>>::new();
        match hc {
            UDAT_HOUR_CYCLE_11 => {
                hour_cycle = <DirectHandle<String>>::from_handle_internalized_string(factory.h11_string());
            }
            UDAT_HOUR_CYCLE_12 => {
                hour_cycle = <DirectHandle<String>>::from_handle_internalized_string(factory.h12_string());
            }
            UDAT_HOUR_CYCLE_23 => {
                hour_cycle = <DirectHandle<String>>::from_handle_internalized_string(factory.h23_string());
            }
            UDAT_HOUR_CYCLE_24 => {
                hour_cycle = <DirectHandle<String>>::from_handle_internalized_string(factory.h24_string());
            }
            _ => {}
        }
        fixed_array.set_value(0, TaggedObject::from_tagged_impl(hour_cycle.deref().base.base), DEFAULT_MODE);
        MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    pub unsafe fn get_numbering_systems(
        isolate: Ptr<Isolate>,
        locale: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSArray> {
        // Let preferred be loc.[[NumberingSystem]].

        // Let locale be loc.[[Locale]].
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _icu_locale = rt::guard(icu_locale);
        let factory = isolate.factory();
        // Assert: locale matches the unicode_locale_id production.

        // Let list be a List of 1 or more numbering system identifiers, which must be
        // String values conforming to the type sequence from UTS 35 Unicode Locale
        // Identifier, section 3.2, sorted in descending preference of those in common
        // use in the locale for formatting numeric values.

        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let mut status = U_ZERO_ERROR;
        let fixed_array = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        rt::object!(string, mut numbering_system = icu_locale.get_unicode_keyword_value({
            rt::local!(v, StringPiece);
            construct_from_str(v.raw(), c"nu".as_ptr());
            *v
        }, status.p()));
        if numbering_system.empty() {
            rt::object!(string, t = Intl::get_numbering_system(icu_locale));
            numbering_system.assign_move(t);
        }
        let str_ = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(numbering_system.c_str(), AllocationType::Young),
        );
        fixed_array.set_value(0, TaggedObject::from_tagged_impl(str_.deref().base.base), DEFAULT_MODE);
        MaybeDirectHandle::from_handle::<JSArray, _>(factory.new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    pub unsafe fn get_time_zones(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<Object> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]])

        // Let locale be loc.[[Locale]].
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), (*Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0)).deref().raw());
        let _icu_locale = rt::guard(icu_locale);
        let factory = isolate.factory();
        // If the unicode_language_id production of locale does not contain the
        // ["-" unicode_region_subtag] sequence, return undefined.
        let region = Ptr::new(get_country(icu_locale.raw()));
        if region.is_null() || rt::strlen(region) == 0 {
            return MaybeDirectHandle::from_handle::<Undefined, _>(factory.undefined_value());
        }
        // Return TimeZonesOfLocale(loc).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.

        // Let region be the substring of locale corresponding to the
        // unicode_region_subtag production of the unicode_language_id.

        // Let list be a List of 1 or more time zone identifiers, which must be String
        // values indicating a Zone or Link name of the IANA Time Zone Database,
        // sorted in descending preference of those in common use in region.
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(create_time_zone_id_enumeration(UCAL_ZONE_TYPE_CANONICAL, region.raw(), ptr::null(), status.p().raw()))));
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        MaybeDirectHandle::from_maybe_direct_handle(Intl::to_js_array(
            isolate,
            Ptr::to(
                &mut rt::scoped(function_5::<*mut string, *const __policy_storage, *const i8>::from_ptrrtcvoid(
                    Ptr::null(),
                ))
                .0,
            ),
            enumeration.get(),
            Ptr::to(&mut rt::scoped(<function_2<*const i8>>::from_ptrrtcvoid(Ptr::null())).0),
            true,
        ))
    }

    pub unsafe fn get_text_info(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSObject> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]]).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.

        let factory = isolate.factory();
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Let dir be "ltr".
        let dir: DirectHandle<String> = {
            rt::scoped!(ManagedPtr<Locale>, t = locale.icu_locale().ptr_locale());
            <DirectHandle<String>>::from_handle_internalized_string(if is_right_to_left(t.arrow().raw()) != 0 {
                factory.rtl_string()
            } else {
                factory.ltr_string()
            })
        };
        // Perform ! CreateDataPropertyOrThrow(info, "direction", dir).
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(info), DirectHandle::from_handle_internalized_string(factory.direction_string()), DirectHandle::from_direct_handle(dir), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, info, factory->direction_string(), dir, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle::from_direct_handle(info)
    }

    pub unsafe fn get_week_info(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSObject> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]]).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.
        let factory = isolate.factory();
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, calendar = {
            rt::scoped!(ManagedPtr<Locale>, t = locale.icu_locale().ptr_locale());
            rt::object!(Locale, t_2 = apply_region_preference(t.deref()));
            unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(create_instance(t_2.raw(), status.p().raw())))
        });
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        // Let fd be the weekday value indicating which day of the week is considered
        // the 'first' day, for calendar purposes, in the locale.
        let fd = weekday_from_e_days_of_week(get_first_day_of_week(calendar.arrow().raw()));
        // Let wi be ! WeekInfoOfLocale(loc).
        // Let we be ! CreateArrayFromList( wi.[[Weekend]] ).
        let mut wi = cast::<FixedArray, FixedArray, _, Handle_2<FixedArray>>(factory.new_fixed_array(
            2,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut length: i32 = 0;
        let mut i: i32 = 1;
        while i <= 7 {
            let day: UCalendarDaysOfWeek = if i == 7 { UCAL_SUNDAY } else { (i + 1) as UCalendarDaysOfWeek };
            let object = calendar.arrow();
            if UCAL_WEEKDAY
                != ((*object.cast::<Ptr<CalendarVtable>>()).get_day_of_week_type)(object.raw(), day, status.p().raw())
            {
                wi.set(length as u32, Smi::from_int(i));
                length = length.wrapping_add(1);
                check_le!(length, 2, c"length <= 2");
            }
            i += 1;
        }
        if length != 2 {
            wi = FixedArray::right_trim_or_empty_handle(isolate, wi, length as u32);
        }
        let we = <DirectHandle<JSArray>>::from_handle(factory.new_js_array_with_elements(
            DirectHandle::from_handle_fixed_array(wi),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        // Perform ! CreateDataPropertyOrThrow(info, "firstDay", fd).
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(info), DirectHandle::from_handle_internalized_string(factory.first_day_string()), DirectHandle::from_handle_number(factory.new_number_from_int(fd)), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty( isolate, info, factory->firstDay_string(), factory->NewNumberFromInt(fd), Just(kDontThrow)) .FromJust()");
        // Perform ! CreateDataPropertyOrThrow(info, "weekend", we).
        check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, DirectHandle::from_direct_handle_js_object(info), DirectHandle::from_handle_internalized_string(factory.weekend_string()), DirectHandle::from_direct_handle_js_array(we), just(ShouldThrow::DontThrow))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, info, factory->weekend_string(), we, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle::from_direct_handle(info)
    }

    pub unsafe fn language(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let factory = isolate.factory();
        rt::scoped!(ManagedPtr<Locale>, icu_locale = locale.icu_locale().ptr_locale());
        let mut language = Ptr::new(get_language(icu_locale.arrow().raw()));
        if rt::strlen(language) == 0 {
            language = LANGUAGE_UND.p().cast();
        }
        DirectHandle::from_handle_string(factory.new_string_from_ascii_checked(language, AllocationType::Young))
    }
}

pub static LANGUAGE_UND: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"und"));

impl JSLocale {
    pub unsafe fn script(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let factory = isolate.factory();
        rt::scoped!(ManagedPtr<Locale>, icu_locale = locale.icu_locale().ptr_locale());
        let script = Ptr::new(get_script(icu_locale.arrow().raw()));
        if rt::strlen(script) == 0 {
            return DirectHandle::from_handle_undefined(factory.undefined_value());
        }
        DirectHandle::from_handle_string(factory.new_string_from_ascii_checked(script, AllocationType::Young))
    }

    pub unsafe fn variants(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let factory = isolate.factory();
        rt::scoped!(
            string,
            variants = string::with_value(
                Ptr::new(get_variant(Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0).arrow().raw())),
                rt::zeroed!(allocator<i8>)
            )
        );
        if variants.length() == 0 {
            return DirectHandle::from_handle_undefined(factory.undefined_value());
        }
        // icu::Locale::getVariants() return the variants in upper case characters
        // with '_', we need to convert it to lower case and '-' before return.
        transform_i8_2(variants.begin_mut(), variants.end_mut(), variants.begin_mut(), |c: u8| -> i8 {
            if c == b'_' {
                return b'-' as i8;
            }
            tolower(c as i32) as i8
        });
        DirectHandle::from_handle_string(factory.new_string_from_ascii_checked(variants.c_str(), AllocationType::Young))
    }

    pub unsafe fn region(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let factory = isolate.factory();
        rt::scoped!(ManagedPtr<Locale>, icu_locale = locale.icu_locale().ptr_locale());
        let region = Ptr::new(get_country(icu_locale.arrow().raw()));
        if rt::strlen(region) == 0 {
            return DirectHandle::from_handle_undefined(factory.undefined_value());
        }
        DirectHandle::from_handle_string(factory.new_string_from_ascii_checked(region, AllocationType::Young))
    }

    pub unsafe fn base_name(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<String> {
        rt::local!(icu_locale, Locale);
        create_from_name(
            icu_locale.raw(),
            get_base_name(Ptr::to(&mut rt::scoped(locale.icu_locale().ptr_locale()).0).arrow().raw()),
        );
        let _icu_locale = rt::guard(icu_locale);
        let mut base_name = rt::room!(string);
        {
            rt::object!(Maybe<string>, t = Intl::to_language_tag(icu_locale));
            t.from_just_move_string(base_name.p());
        }
        let _base_name = rt::guard(base_name.p());
        DirectHandle::from_handle(
            isolate.factory().new_string_from_ascii_checked(base_name.c_str(), AllocationType::Young),
        )
    }

    pub unsafe fn calendar(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        unicode_keyword_value(isolate, locale, c"ca".p())
    }

    pub unsafe fn case_first(
        isolate: Ptr<Isolate>,
        locale: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        unicode_keyword_value(isolate, locale, c"kf".p())
    }

    pub unsafe fn collation(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        unicode_keyword_value(isolate, locale, c"co".p())
    }

    pub unsafe fn first_day_of_week(
        isolate: Ptr<Isolate>,
        locale: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        unicode_keyword_value(isolate, locale, c"fw".p())
    }

    pub unsafe fn hour_cycle(
        isolate: Ptr<Isolate>,
        locale: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        unicode_keyword_value(isolate, locale, c"hc".p())
    }

    pub unsafe fn numeric(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<Object, Handle<Object>> {
        let factory = isolate.factory();
        rt::scoped!(ManagedPtr<Locale>, icu_locale = locale.icu_locale().ptr_locale());
        let mut status = U_ZERO_ERROR;
        rt::object!(string, mut numeric = icu_locale.arrow().get_unicode_keyword_value({
            rt::local!(v, StringPiece);
            construct_from_str(v.raw(), c"kn".as_ptr());
            *v
        }, status.p()));
        DirectHandle::<Object, Handle<Object>>::from_handle_boolean(
            factory.to_boolean(eq_str(numeric.p(), c"true".p())),
        )
    }

    pub unsafe fn numbering_system(
        isolate: Ptr<Isolate>,
        locale: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        unicode_keyword_value(isolate, locale, c"nu".p())
    }

    pub unsafe fn to_string(ret: Ptr<string>, locale: DirectHandle<Self>) {
        rt::scoped!(ManagedPtr<Locale>, icu_locale = locale.icu_locale().ptr_locale());
        rt::object!(Maybe<string>, t = Intl::to_language_tag(icu_locale.deref()));
        t.from_just_move_string(ret);
    }

    pub unsafe fn to_string_isolate(isolate: Ptr<Isolate>, locale: DirectHandle<Self>) -> DirectHandle<String> {
        rt::object!(string, locale_str = Self::to_string(locale));
        DirectHandle::from_handle(
            isolate.factory().new_string_from_ascii_checked(locale_str.c_str(), AllocationType::Young),
        )
    }
}
