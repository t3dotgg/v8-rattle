// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-locale-inl.h, src/objects/js-locale.cc, src/objects/js-locale.h

use crate::imports::{
    add_likely_subtags, assign, assign_move, build, canonicalize, clone_const, construct_2, construct_copy,
    construct_from_str, construct_with_language, create_from_name, create_instance, create_instance_3,
    create_time_zone_id_enumeration, get_base_name, get_country, get_default_hour_cycle, get_first_day_of_week,
    get_keyword_values_for_locale, get_keyword_values_for_locale_2, get_language, get_name, get_script, get_variant,
    is_right_to_left, minimize_subtags, set_language, set_language_tag, set_locale, set_region, set_script,
    set_unicode_locale_keyword, set_variant, strcmp, uloc_to_legacy_key_78, uloc_to_legacy_type_78,
    uloc_to_unicode_locale_type_78,
};
use crate::include::v8_internal::ICU_LOCALE_TAG;
use crate::include::v8_maybe::{Maybe, MaybeStringView, NULL_MAYBE, just_move, nothing_bool};
use crate::lib::algorithm::{transform_i8, transform_i8_2};
use crate::lib::array::{ArrayStringView3, ArrayStringView4, array};
use crate::lib::ctype::{tolower, toupper};
use crate::lib::functional::{function_24, function_3};
use crate::lib::memory::{
    UniquePtrCalendar, UniquePtrDateTimePatternGenerator, UniquePtrLocale, UniquePtrStringEnumeration,
    UniquePtrStringTreeNode, allocator, shared_ptr, shared_ptr_shared_ptr_default_delete,
};
use crate::lib::optional::OptionalStringView;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringView, SpanStringViewBasicStringViewConst};
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::utypes::{
    U_ILLEGAL_ARGUMENT_ERROR, U_ZERO_ERROR, u_failure, u_success,
};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, CalendarVtable, EDaysOfWeek};
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_SUNDAY, UCAL_WEEKDAY, UCAL_ZONE_TYPE_CANONICAL, UCalendarDaysOfWeek,
};
use crate::lib::third_party::icu::source::i18n::unicode::udat::{
    UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24,
};
use crate::lib::tree::TreeNodeI8CharTraitsString;
use crate::lib::vector::VectorStringViewAllocator;
use crate::src::base::bounds::{is_in_range_i8, is_in_range_usize};
use crate::src::base::logging::{check, check_le_2};
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline;
use crate::src::execution::isolate::{Isolate, maybe_return, throw_new_error};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::intl_objects;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::option_utils::{get_bool_option, get_string_option, get_string_option_string_view_string_view};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::TaggedMember;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLocale {
    pub base: JSObject,
    pub icu_locale: TaggedMember<Foreign>,
}

impl JSLocale {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn icu_locale(this: *const Self) -> Tagged<Managed<Locale>> {
        cast::<Tagged<Foreign>, Tagged<Managed<Locale>>, Managed<Locale>, Foreign>((*this).icu_locale.load())
    }

    #[inline]
    pub unsafe fn set_icu_locale(this: *mut Self, value: Tagged<Managed<Locale>>, mode: WriteBarrierMode) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_locale,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<Locale>>(value),
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionData {
    pub object_key: rt::MemberFn,
    pub key: *const i8,
    pub possible_values: SpanStringViewBasicStringViewConst,
    pub is_bool_value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueAndType {
    pub value: *const i8,
    pub type_: *const i8,
}

/// Inserts tags from options into locale string.
pub unsafe fn insert_options_into_locale(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    builder: *mut LocaleBuilder,
) -> Maybe<bool> {
    let empty_values = SpanStringViewBasicStringView::new_2();
    let option_to_unicode_tag_map = array::<OptionData, 7> {
        __elems: [
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::calendar_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"ca".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_span(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::collation_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"co".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_span(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::first_day_of_week_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"fw".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_span(empty_values),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::hour_cycle_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"hc".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_array_arr::<4>(HOUR_CYCLE_VALUES.p()),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::case_first_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"kf".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_array_arr::<3>(CASE_FIRST_VALUES.p()),
                is_bool_value: false,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::numeric_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"kn".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_span(empty_values),
                is_bool_value: true,
            },
            OptionData {
                object_key: rt::MemberFn::new(
                    FactoryBase::<Factory>::numbering_system_string
                        as unsafe fn(*mut FactoryBase<Factory>) -> Handle<InternalizedString>,
                ),
                key: c"nu".as_ptr(),
                possible_values: SpanStringViewBasicStringViewConst::from_span(empty_values),
                is_bool_value: false,
            },
        ],
    };
    // TODO(cira): Pass in values as per the spec to make this to be
    // spec compliant.

    for option_to_bcp47 in rt::each(
        array::<OptionData, 7>::begin_const(&raw const option_to_unicode_tag_map).__i,
        array::<OptionData, 7>::end_const(&raw const option_to_unicode_tag_map).__i,
    ) {
        let mut value_bool = false;
        let object = Isolate::factory(isolate);
        let name = DirectHandle::<String>::from_handle_internalized_string((*option_to_bcp47)
            .object_key
            .get::<unsafe fn(
            *mut Factory,
        )
            -> Handle<InternalizedString>, _>(
            object
        )(
            (*option_to_bcp47).object_key.adjust(object),
        ));
        let mut found = false;
        let mut value_str = basic_string_view::<i8, CharTraitsI8>::new();
        rt::object!(basic_string<i8>, owned = <basic_string<i8>>::construct());
        if (*option_to_bcp47).is_bool_value {
            if !Maybe::<bool>::to(
                &get_bool_option(isolate, options, name, c"locale".as_ptr(), &raw mut value_bool),
                &raw mut found,
            ) {
                return Maybe::<bool>::new_bool();
            }
        } else if (*option_to_bcp47).possible_values.empty() {
            // We just wish to fetch the string
            let mut output = DirectHandle::<String>::new();
            if !Maybe::<bool>::to(
                &get_string_option(isolate, options, name, c"locale".as_ptr(), &raw mut output),
                &raw mut found,
            ) {
                return Maybe::<bool>::new_bool();
            }
            if found {
                {
                    rt::temp!(t, basic_string<i8>);
                    String::to_std_string(t.p(), output.arrow().arrow().arrow());
                    <basic_string<i8>>::assign_move(owned, t.live());
                }
                value_str = <basic_string<i8>>::to_string_view(owned);
            }
        } else {
            // The string is expected to be in a particular set.
            if !MaybeStringView::to_ptr_2(
                &get_string_option_string_view_string_view(
                    isolate,
                    options,
                    name,
                    c"locale".as_ptr(),
                    (*option_to_bcp47).possible_values,
                    (*option_to_bcp47).possible_values,
                    OptionalStringView::from_v(basic_string_view::<i8, CharTraitsI8>::new()),
                ),
                &raw mut value_str,
            ) {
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
        if strcmp((*option_to_bcp47).key, c"fw".as_ptr()) == 0 {
            for value_to_type in rt::each(
                array::<ValueAndType, 8>::begin_const(FIRST_DAY_VALUES_AND_TYPES.p()).__i,
                array::<ValueAndType, 8>::end_const(FIRST_DAY_VALUES_AND_TYPES.p()).__i,
            ) {
                if strcmp(type_, (*value_to_type).value) == 0 {
                    type_ = (*value_to_type).type_;
                    break;
                }
            }
        } else if (*option_to_bcp47).is_bool_value {
            type_ = if value_bool { c"true".as_ptr() } else { c"false".as_ptr() };
        }
        // Overwrite existing, or insert new key-value to the locale string.
        if uloc_to_legacy_type_78(uloc_to_legacy_key_78((*option_to_bcp47).key), type_).is_null() {
            return just_move::<bool>(false);
        }
        set_unicode_locale_keyword(
            builder,
            {
                rt::local!(StringPiece, v = construct_from_str((*option_to_bcp47).key));
                *v
            },
            {
                rt::local!(StringPiece, v = construct_from_str(type_));
                *v
            },
        );
    }
    just_move::<bool>(true)
}

pub static HOUR_CYCLE_VALUES: rt::Const<ArrayStringView4> = rt::Const::new(ArrayStringView4 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"h11".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"h12".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"h23".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"h24".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ],
});

pub static CASE_FIRST_VALUES: rt::Const<ArrayStringView3> = rt::Const::new(ArrayStringView3 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"upper".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"lower".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"false".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ],
});

pub static FIRST_DAY_VALUES_AND_TYPES: rt::Const<array<ValueAndType, 8>> = rt::Const::new(array::<ValueAndType, 8> {
    __elems: [
        ValueAndType { value: c"0".as_ptr(), type_: c"sun".as_ptr() },
        ValueAndType { value: c"1".as_ptr(), type_: c"mon".as_ptr() },
        ValueAndType { value: c"2".as_ptr(), type_: c"tue".as_ptr() },
        ValueAndType { value: c"3".as_ptr(), type_: c"wed".as_ptr() },
        ValueAndType { value: c"4".as_ptr(), type_: c"thu".as_ptr() },
        ValueAndType { value: c"5".as_ptr(), type_: c"fri".as_ptr() },
        ValueAndType { value: c"6".as_ptr(), type_: c"sat".as_ptr() },
        ValueAndType { value: c"7".as_ptr(), type_: c"sun".as_ptr() },
    ],
});

pub unsafe fn unicode_keyword_value(
    isolate: *mut Isolate,
    locale: DirectHandle<JSLocale>,
    key: *const i8,
) -> DirectHandle<Object> {
    rt::scoped!(
        ManagedPtr<Locale>,
        icu_locale =
            Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(JSLocale::icu_locale(locale.arrow().arrow().arrow()).arrow())
    );
    let mut status = U_ZERO_ERROR;
    let mut value = rt::room!(basic_string<i8>);
    Locale::get_unicode_keyword_value(
        &raw mut value,
        ManagedPtr::<Locale>::arrow(&raw mut icu_locale),
        {
            rt::local!(StringPiece, v = construct_from_str(key));
            *v
        },
        &raw mut status,
    );
    let _value = rt::guard(&raw mut value);
    if status == U_ILLEGAL_ARGUMENT_ERROR || <basic_string<i8>>::empty(&raw const value) {
        return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    if eq_str(&raw const value, c"yes".as_ptr()) {
        <basic_string<i8>>::assign_str_2(&raw mut value, c"true".as_ptr());
    }
    if eq_str(&raw const value, c"true".as_ptr()) && strcmp(key, c"kf".as_ptr()) == 0 {
        return DirectHandle::from_handle_string(Factory::new_string_from_static_chars::<1>(
            Isolate::factory(isolate),
            rt::EMPTY.as_ptr() as *const [i8; 1],
            AllocationType::Young,
        ));
    }
    DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        <basic_string<i8>>::c_str(&raw const value),
        AllocationType::Young,
    ))
}

pub unsafe fn is_check_range(
    str_: basic_string_view<i8, CharTraitsI8>,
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

pub unsafe fn is_alpha(str_: basic_string_view<i8, CharTraitsI8>, min: usize, max: usize) -> bool {
    is_check_range(str_, min, max, IsAlphaClosure::to_fn(&IsAlphaClosure { _empty: 0 }))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAlphaClosure {
    pub _empty: u8,
}

impl IsAlphaClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool {
        is_in_range_i8(c, b'a' as i8, b'z' as i8) || is_in_range_i8(c, b'A' as i8, b'Z' as i8)
    }
}

pub unsafe fn is_digit(str_: basic_string_view<i8, CharTraitsI8>, min: usize, max: usize) -> bool {
    is_check_range(str_, min, max, IsDigitClosure::to_fn(&IsDigitClosure { _empty: 0 }))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsDigitClosure {
    pub _empty: u8,
}

impl IsDigitClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { is_in_range_i8(c, b'0' as i8, b'9' as i8) }
}

pub unsafe fn is_alphanum(str_: basic_string_view<i8, CharTraitsI8>, min: usize, max: usize) -> bool {
    is_check_range(str_, min, max, IsAlphanumClosure::to_fn(&IsAlphanumClosure { _empty: 0 }))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAlphanumClosure {
    pub _empty: u8,
}

impl IsAlphanumClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool {
        is_in_range_i8(c, b'a' as i8, b'z' as i8)
            || is_in_range_i8(c, b'A' as i8, b'Z' as i8)
            || is_in_range_i8(c, b'0' as i8, b'9' as i8)
    }
}

pub unsafe fn is_unicode_language_subtag(value: basic_string_view<i8, CharTraitsI8>) -> bool {
    // unicode_language_subtag = alpha{2,3} | alpha{5,8};
    is_alpha(value, 2, 3) || is_alpha(value, 5, 8)
}

pub unsafe fn is_unicode_script_subtag(value: basic_string_view<i8, CharTraitsI8>) -> bool {
    // unicode_script_subtag = alpha{4} ;
    is_alpha(value, 4, 4)
}

pub unsafe fn is_unicode_region_subtag(value: basic_string_view<i8, CharTraitsI8>) -> bool {
    // unicode_region_subtag = (alpha{2} | digit{3});
    is_alpha(value, 2, 2) || is_digit(value, 3, 3)
}

pub unsafe fn is_digit_alphanum3(value: basic_string_view<i8, CharTraitsI8>) -> bool {
    value.length() == 4
        && is_in_range_i8(*value.index(0), b'0' as i8, b'9' as i8)
        && is_alphanum(value.substr_i8(1, usize::MAX), 3, 3)
}

pub unsafe fn is_unicode_variant_subtag(value: basic_string_view<i8, CharTraitsI8>) -> bool {
    // unicode_variant_subtag = (alphanum{5,8} | digit alphanum{3}) ;
    is_alphanum(value, 5, 8) || is_digit_alphanum3(value)
}

pub unsafe fn is_extension_singleton(value: basic_string_view<i8, CharTraitsI8>) -> bool { is_alphanum(value, 1, 1) }

pub unsafe fn weekday_from_e_days_of_week(e_days_of_week: EDaysOfWeek) -> i32 {
    if e_days_of_week == Calendar::SUNDAY { 7 } else { (e_days_of_week as i32).wrapping_sub(1) }
}

impl JSLocale {
    /// Help function to check well-formed
    /// "(3*8alphanum) *("-" (3*8alphanum)) sequence" sequence
    /// Implemented as iteration instead of recursion to avoid stack overflow for
    /// very long input strings.
    pub unsafe fn is38_alpha_num_list(in_: basic_string_view<i8, CharTraitsI8>) -> bool {
        let mut value = in_;
        loop {
            let found_dash = value.find_i8(b'-' as i8, 0);
            if found_dash == usize::MAX {
                return is_alphanum(value, 3, 8);
            }
            if !is_alphanum(value.substr_i8(0, found_dash), 3, 8) {
                return false;
            }
            value = value.substr_i8(found_dash + 1, usize::MAX);
        }
    }

    /// Help function to check well-formed "3alpha"
    pub unsafe fn is3_alpha(value: basic_string_view<i8, CharTraitsI8>) -> bool { is_alpha(value, 3, 3) }

    /// Help function to validate locale by other Intl objects.
    /// TODO(ftang) Replace the following check w/ icu::LocaleBuilder
    /// once ICU64 land in March 2019.
    pub unsafe fn starts_with_unicode_language_id(value: basic_string_view<i8, CharTraitsI8>) -> bool {
        // unicode_language_id =
        // unicode_language_subtag (sep unicode_script_subtag)?
        //   (sep unicode_region_subtag)? (sep unicode_variant_subtag)* ;
        if value.empty() {
            return false;
        }
        rt::scoped!(VectorStringViewAllocator, tokens = VectorStringViewAllocator::new());
        let mut token_start: usize = 0;
        let mut token_end: usize = 0;
        while token_end < value.size() {
            if *value.index(token_end) as u8 == b'-' {
                VectorStringViewAllocator::emplace_back::<*const i8, usize, *const i8, usize>(
                    &raw mut tokens,
                    value.index(token_start),
                    token_end.wrapping_sub(token_start),
                );
                token_start = token_end + 1;
            }
            token_end += 1;
        }
        if token_start != token_end {
            VectorStringViewAllocator::emplace_back::<*const i8, usize, *const i8, usize>(
                &raw mut tokens,
                value.index(token_start),
                token_end.wrapping_sub(token_start),
            );
        }
        // length >= 1
        if !is_unicode_language_subtag(*VectorStringViewAllocator::index(&raw mut tokens, 0)) {
            return false;
        }
        if VectorStringViewAllocator::size(&raw const tokens) == 1 {
            return true;
        }
        // length >= 2
        if is_extension_singleton(*VectorStringViewAllocator::index(&raw mut tokens, 1)) {
            return true;
        }
        let mut index: usize = 1;
        if is_unicode_script_subtag(*VectorStringViewAllocator::index(&raw mut tokens, index)) {
            index = index.wrapping_add(1);
            if index == VectorStringViewAllocator::size(&raw const tokens) {
                return true;
            }
        }
        if is_unicode_region_subtag(*VectorStringViewAllocator::index(&raw mut tokens, index)) {
            index = index.wrapping_add(1);
        }
        while index < VectorStringViewAllocator::size(&raw const tokens) {
            if is_extension_singleton(*VectorStringViewAllocator::index(&raw mut tokens, index)) {
                return true;
            }
            if !is_unicode_variant_subtag(*VectorStringViewAllocator::index(&raw mut tokens, index)) {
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
pub unsafe fn is_valid_variants(variants: basic_string_view<i8, CharTraitsI8>) -> bool {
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
                rt::object!(
                    basic_string<i8>,
                    subtag = <basic_string<i8>>::construct_with_t(
                        variants.substr_i8(start, i.wrapping_sub(start)),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                transform_i8_2::<IsValidVariantsClosure>(
                    <basic_string<i8>>::begin(subtag),
                    <basic_string<i8>>::end(subtag),
                    <basic_string<i8>>::begin(subtag),
                    IsValidVariantsClosure { _empty: 0 },
                );
                if !SetStringString::insert::<TreeNodeI8CharTraitsString, basic_string<i8>, (), UniquePtrStringTreeNode>(set, subtag).second {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValidVariantsClosure {
    pub _empty: u8,
}

impl IsValidVariantsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i8 { tolower(c as i32) as i8 }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, c: u8) -> i8;
}

impl Call for IsValidVariantsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u8) -> i8 { IsValidVariantsClosure::call(this, c) }
}

pub unsafe fn apply_options_to_tag(
    isolate: *mut Isolate,
    tag: DirectHandle<String>,
    options: DirectHandle<JSReceiver>,
    builder: *mut LocaleBuilder,
) -> Maybe<bool> {
    if String::length(tag.arrow().arrow().arrow()) == 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::LocaleNotEmpty).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    rt::object!(basic_string<i8>, bcp47_tag = String::to_std_string(tag.arrow().arrow().arrow()));
    set_language_tag(builder, StringPiece::from_string(bcp47_tag));
    // 2. If IsStructurallyValidLanguageTag(tag) is false, throw a RangeError
    // exception.
    if !JSLocale::starts_with_unicode_language_id(basic_string_view::<i8, CharTraitsI8>::from_s(
        <basic_string<i8>>::c_str(bcp47_tag),
    )) {
        return just_move::<bool>(false);
    }
    let mut status = U_ZERO_ERROR;
    rt::object!(Locale, canonicalized = build(builder, &raw mut status));
    canonicalize(canonicalized, &raw mut status);
    if u_failure(status) != 0 {
        return just_move::<bool>(false);
    }
    set_locale(builder, canonicalized);
    // 3. Let language be ? GetOption(options, "language", "string", undefined,
    // undefined).
    let mut language_str = DirectHandle::<String>::new();
    let maybe_language = get_string_option(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::language_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut language_str,
    );
    maybe_return!(maybe_language, nothing_bool());
    // 4. If language is not undefined, then
    if Maybe::<bool>::from_just(&raw const maybe_language) {
        rt::object!(basic_string<i8>, language_stdstr = String::to_std_string(language_str.arrow().arrow().arrow()));
        set_language(builder, StringPiece::from_string(language_stdstr));
        {
            rt::temp!(t, Locale);
            build(t.p(), builder, &raw mut status);
            t.live();
        }
        // a. If language does not match the unicode_language_subtag production,
        //    throw a range_error exception.
        if u_failure(status) != 0
            || <basic_string<i8>>::empty(language_stdstr)
            || is_alpha(<basic_string<i8>>::to_string_view(language_stdstr), 4, 4)
        {
            return just_move::<bool>(false);
        }
    }
    // 5. Let script be ? GetOption(options, "script", "string", undefined,
    // undefined).
    let mut script_str = DirectHandle::<String>::new();
    let maybe_script = get_string_option(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::script_string_2::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut script_str,
    );
    maybe_return!(maybe_script, nothing_bool());
    // 6. If script is not undefined, then
    if Maybe::<bool>::from_just(&raw const maybe_script) {
        rt::object!(basic_string<i8>, script_stdstr = String::to_std_string(script_str.arrow().arrow().arrow()));
        set_script(builder, StringPiece::from_string(script_stdstr));
        {
            rt::temp!(t, Locale);
            build(t.p(), builder, &raw mut status);
            t.live();
        }
        // a. If script does not match the unicode_script_subtag production, throw
        //    a range_error exception.
        if u_failure(status) != 0 || <basic_string<i8>>::empty(script_stdstr) {
            return just_move::<bool>(false);
        }
    }
    // 7. Let region be ? GetOption(options, "region", "string", undefined,
    // undefined).
    let mut region_str = DirectHandle::<String>::new();
    let maybe_region = get_string_option(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::region_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut region_str,
    );
    maybe_return!(maybe_region, nothing_bool());
    // 8. If region is not undefined, then
    if Maybe::<bool>::from_just(&raw const maybe_region) {
        rt::object!(basic_string<i8>, region_stdstr = String::to_std_string(region_str.arrow().arrow().arrow()));
        // a. If region does not match the region production, throw a RangeError
        // exception.
        set_region(builder, StringPiece::from_string(region_stdstr));
        {
            rt::temp!(t, Locale);
            build(t.p(), builder, &raw mut status);
            t.live();
        }
        if u_failure(status) != 0 || <basic_string<i8>>::empty(region_stdstr) {
            return just_move::<bool>(false);
        }
    }
    // 8. Let variants be ? GetOption(options, "variants", string, empty,
    // GetLocaleVariants(baseName)).
    let mut variants_str = DirectHandle::<String>::new();
    let maybe_variants = get_string_option(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::variants_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        c"ApplyOptionsToTag".as_ptr(),
        &raw mut variants_str,
    );
    maybe_return!(maybe_variants, nothing_bool());
    // 9. If variants is not undefined, then
    if Maybe::<bool>::from_just(&raw const maybe_variants) {
        // a. If variants is the empty String, throw a RangeError exception.
        // b. Let lowerVariants be the ASCII-lowercase of variants.
        rt::object!(basic_string<i8>, variants_stdstr = String::to_std_string(variants_str.arrow().arrow().arrow()));
        // e. If variantSubtags contains any duplicate elements, throw a
        // range_error exception.
        // Check is_valid_variants before builder->setVariant() so overlong variants
        // do not produce a bogus icu::Locale inside LocaleBuilder::build().
        if !is_valid_variants(<basic_string<i8>>::to_string_view(variants_stdstr)) {
            return just_move::<bool>(false);
        }
        // c. Let variantSubtags be StringSplitToList(lowerVariants, "-").
        // d. For each element variant of variantSubtags, do
        // i. If variant cannot be matched by the unicode_variant_subtag Unicode
        // locale nonterminal, throw a range_error exception.
        set_variant(builder, StringPiece::from_string(variants_stdstr));
        rt::object!(Locale, built = build(builder, &raw mut status));
        if u_failure(status) != 0 || Locale::is_bogus(built) != 0 {
            return just_move::<bool>(false);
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
    just_move::<bool>(true)
}

impl JSLocale {
    /// Creates locale object with properties derived from input locale string
    /// and options.
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locale_str: DirectHandle<String>,
        options: DirectHandle<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        rt::object!(LocaleBuilder, builder = construct_2());
        let maybe_apply = apply_options_to_tag(isolate, locale_str, options, builder);
        maybe_return!(maybe_apply, MaybeDirectHandle::<Self>::new());
        if !Maybe::<bool>::from_just(&raw const maybe_apply) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::LocaleBadParameters)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let maybe_insert = insert_options_into_locale(isolate, options, builder);
        maybe_return!(maybe_insert, MaybeDirectHandle::<Self>::new());
        let mut status = U_ZERO_ERROR;
        rt::object!(Locale, icu_locale = build(builder, &raw mut status));
        canonicalize(icu_locale, &raw mut status);
        if !Maybe::<bool>::from_just(&raw const maybe_insert)
            || u_failure(status) != 0
            || Locale::is_bogus(icu_locale) != 0
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::LocaleBadParameters)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 31. Set locale.[[Locale]] to r.[[locale]].
        let managed_locale = Managed::<Locale>::from(
            isolate,
            0,
            <shared_ptr<Locale>>::with_p::<UniquePtrLocale, Locale, shared_ptr_shared_ptr_default_delete<Locale, Locale>>(
                clone_const(icu_locale),
            ),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let locale = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
        ));
        Self::set_icu_locale(
            locale.arrow().arrow().arrow(),
            managed_locale.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(locale)
    }
}

pub unsafe fn construct(isolate: *mut Isolate, icu_locale: *const Locale) -> MaybeDirectHandle<JSLocale> {
    let managed_locale = Managed::<Locale>::from(
        isolate,
        0,
        <shared_ptr<Locale>>::with_p::<UniquePtrLocale, Locale, shared_ptr_shared_ptr_default_delete<Locale, Locale>>(
            clone_const(icu_locale),
        ),
        AllocationType::Young,
    );
    let constructor = DirectHandle::<JSFunction>::with_object(
        Context::intl_locale_function(Isolate::native_context(isolate).arrow().arrow() as *const Context),
        isolate,
    );
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::get_derived_map(
        isolate,
        constructor,
        DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
    )
    .to_direct_handle(&raw mut map)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let locale = DirectHandle::<JSLocale>::from_handle(cast::<Handle<JSObject>, Handle<JSLocale>, JSLocale, JSObject>(
        Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
    ));
    JSLocale::set_icu_locale(
        locale.arrow().arrow().arrow(),
        managed_locale.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    MaybeDirectHandle::from_direct_handle(locale)
}

impl JSLocale {
    pub unsafe fn maximize(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        // ICU has limitation on the length of the locale while addLikelySubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::object!(
            Locale,
            source = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        rt::object!(Locale, result = create_from_name(get_base_name(source)));
        let mut status = U_ZERO_ERROR;
        add_likely_subtags(result, &raw mut status);
        if rt::strlen(get_base_name(source)) != rt::strlen(get_base_name(result)) {
            // Base name is changed
            if rt::strlen(get_base_name(source)) != rt::strlen(get_name(source)) {
                // the source has extensions, get the extensions from the source.
                {
                    rt::temp!(t, LocaleBuilder);
                    rt::temp!(t_2, Locale);
                    build(
                        t_2.p(),
                        set_variant(
                            set_script(
                                set_region(
                                    set_language(
                                        set_locale(
                                            {
                                                construct_2(t.p());
                                                t.live()
                                            },
                                            source,
                                        ),
                                        {
                                            rt::local!(StringPiece, v = construct_from_str(get_language(result)));
                                            *v
                                        },
                                    ),
                                    {
                                        rt::local!(StringPiece, v = construct_from_str(get_country(result)));
                                        *v
                                    },
                                ),
                                {
                                    rt::local!(StringPiece, v = construct_from_str(get_script(result)));
                                    *v
                                },
                            ),
                            {
                                rt::local!(StringPiece, v = construct_from_str(get_variant(result)));
                                *v
                            },
                        ),
                        &raw mut status,
                    );
                    assign_move(result, t_2.live());
                }
            }
        } else {
            // Base name is not changed
            assign(result, source);
        }
        if u_failure(status) != 0 || Locale::is_bogus(result) != 0 {
            // Due to https://unicode-org.atlassian.net/browse/ICU-21639
            // Valid but super long locale will fail. Just throw here for now.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::LocaleBadParameters)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct(isolate, result)
    }

    pub unsafe fn minimize(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        // ICU has limitation on the length of the locale while minimizeSubtags
        // is called. Work around the issue by only perform addLikelySubtags
        // on the base locale and merge the extension if needed.
        rt::object!(
            Locale,
            source = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        rt::object!(Locale, result = create_from_name(get_base_name(source)));
        let mut status = U_ZERO_ERROR;
        minimize_subtags(result, &raw mut status);
        if strcmp(get_base_name(source), get_base_name(result)) != 0 {
            // Base name is changed
            if rt::strlen(get_base_name(source)) != rt::strlen(get_name(source)) {
                // the source has extensions, get the extensions from the source.
                {
                    rt::temp!(t, LocaleBuilder);
                    rt::temp!(t_2, Locale);
                    build(
                        t_2.p(),
                        set_variant(
                            set_script(
                                set_region(
                                    set_language(
                                        set_locale(
                                            {
                                                construct_2(t.p());
                                                t.live()
                                            },
                                            source,
                                        ),
                                        {
                                            rt::local!(StringPiece, v = construct_from_str(get_language(result)));
                                            *v
                                        },
                                    ),
                                    {
                                        rt::local!(StringPiece, v = construct_from_str(get_country(result)));
                                        *v
                                    },
                                ),
                                {
                                    rt::local!(StringPiece, v = construct_from_str(get_script(result)));
                                    *v
                                },
                            ),
                            {
                                rt::local!(StringPiece, v = construct_from_str(get_variant(result)));
                                *v
                            },
                        ),
                        &raw mut status,
                    );
                    assign_move(result, t_2.live());
                }
            }
        } else {
            // Base name is not changed
            assign(result, source);
        }
        if u_failure(status) != 0 || Locale::is_bogus(result) != 0 {
            // Due to https://unicode-org.atlassian.net/browse/ICU-21639
            // Valid but super long locale will fail. Just throw here for now.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::LocaleBadParameters)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct(isolate, result)
    }
}

pub unsafe fn get_keyword_values_from_locale_calendar(
    isolate: *mut Isolate,
    key: *const i8,
    unicode_key: *const i8,
    locale: *const Locale,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut status = U_ZERO_ERROR;
    let mut ext = rt::room!(basic_string<i8>);
    Locale::get_unicode_keyword_value(
        &raw mut ext,
        locale,
        {
            rt::local!(StringPiece, v = construct_from_str(unicode_key));
            *v
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !<basic_string<i8>>::empty(&raw const ext) {
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const ext),
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        return MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = UniquePtrStringEnumeration::with_p(get_keyword_values_for_locale(
            key,
            locale,
            commonly_used as i8,
            &raw mut status
        ))
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate);
    }
    {
        rt::temp!(t, function_24);
        rt::temp!(t_2, function_3<*const i8>);
        function_24::construct::<GetKeywordValuesFromLocaleClosure<Calendar>>(
            t.p(),
            GetKeywordValuesFromLocaleClosure::<Calendar> { unicode_key, _of: std::marker::PhantomData },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct(t_2.p(), removes);
                t_2.live()
            },
            sort,
        )
    }
}

pub unsafe fn get_keyword_values_from_locale_collator(
    isolate: *mut Isolate,
    key: *const i8,
    unicode_key: *const i8,
    locale: *const Locale,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut status = U_ZERO_ERROR;
    let mut ext = rt::room!(basic_string<i8>);
    Locale::get_unicode_keyword_value(
        &raw mut ext,
        locale,
        {
            rt::local!(StringPiece, v = construct_from_str(unicode_key));
            *v
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !<basic_string<i8>>::empty(&raw const ext) {
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const ext),
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        return MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    status = U_ZERO_ERROR;
    rt::scoped!(
        UniquePtrStringEnumeration,
        enumeration = UniquePtrStringEnumeration::with_p(get_keyword_values_for_locale_2(
            key,
            locale,
            commonly_used as i8,
            &raw mut status
        ))
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate);
    }
    {
        rt::temp!(t, function_24);
        rt::temp!(t_2, function_3<*const i8>);
        function_24::construct::<GetKeywordValuesFromLocaleClosure<Collator>>(
            t.p(),
            GetKeywordValuesFromLocaleClosure::<Collator> { unicode_key, _of: std::marker::PhantomData },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct(t_2.p(), removes);
                t_2.live()
            },
            sort,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeywordValuesFromLocaleClosure<T> {
    pub unicode_key: *const i8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GetKeywordValuesFromLocaleClosure<T> {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        <basic_string<i8>>::construct_with_s(
            ret,
            uloc_to_unicode_locale_type_78((*this).unicode_key, value),
            rt::zeroed!(allocator<i8>),
        );
    }
}

impl<T: Copy> intl_objects::Call<basic_string<i8>, *const i8> for GetKeywordValuesFromLocaleClosure<T> {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, value: *const i8) {
        GetKeywordValuesFromLocaleClosure::<T>::call(ret, this, value)
    }
}

/// https://tc39.es/ecma402/#sec-canonicalunicodesubdivision
pub unsafe fn canonical_unicode_subdivision(ret: *mut basic_string<i8>, icu_locale: *const Locale, key: *const i8) {
    let mut status = U_ZERO_ERROR;
    // 1. Let subdivision be UnicodeExtensionValue(locale, key).
    let mut subdivision = rt::room!(basic_string<i8>);
    Locale::get_unicode_keyword_value(
        &raw mut subdivision,
        icu_locale,
        {
            rt::local!(StringPiece, v = construct_from_str(key));
            *v
        },
        &raw mut status,
    );
    let _subdivision = rt::guard(&raw mut subdivision);
    // 2. If subdivision is ~empty~, return undefined.
    if u_failure(status) != 0 || <basic_string<i8>>::empty(&raw const subdivision) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
    let sub_view = <basic_string<i8>>::to_string_view(&raw const subdivision);
    let region: basic_string_view<i8, CharTraitsI8> =
        if sub_view.length() >= 4 && is_digit(sub_view.substr_i8(0, 3), 3, 3) {
            if !is_alphanum(sub_view.substr_i8(3, usize::MAX), 1, 4) {
                <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            sub_view.substr_i8(0, 3)
        } else {
            if sub_view.length() < 3
                || !is_alpha(sub_view.substr_i8(0, 2), 2, 2)
                || !is_alphanum(sub_view.substr_i8(2, usize::MAX), 1, 4)
            {
                <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            sub_view.substr_i8(0, 2)
        };
    // 5. Let regionLocale be the string-concatenation of "und-" and region.
    // 6. Set regionLocale to CanonicalizeUnicodeLocaleId(regionLocale).
    // 7. Return GetLocaleRegion(regionLocale).
    <basic_string<i8>>::construct_with_t(ret, region, rt::zeroed!(allocator<i8>));
    let _result = rt::guard(ret);
    transform_i8::<CanonicalUnicodeSubdivisionClosure>(
        <basic_string<i8>>::begin(ret),
        <basic_string<i8>>::end(ret),
        <basic_string<i8>>::begin(ret),
        CanonicalUnicodeSubdivisionClosure { _empty: 0 },
    );
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalUnicodeSubdivisionClosure {
    pub _empty: u8,
}

impl CanonicalUnicodeSubdivisionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i32 { toupper(c as i32) }
}

impl turbolev_frontend_pipeline::Call for CanonicalUnicodeSubdivisionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u8) -> i32 { CanonicalUnicodeSubdivisionClosure::call(this, c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionPreferenceRecord {
    pub region: basic_string<i8>,
    pub region_override: basic_string<i8>,
}

impl RegionPreferenceRecord {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).region_override);
        <basic_string<i8>>::destroy(&raw mut (*this).region);
    }
}

impl rt::Destroy for RegionPreferenceRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionPreferenceRecord) { RegionPreferenceRecord::destroy(this) }
}

/// https://tc39.es/ecma402/#sec-regionpreference
pub unsafe fn region_preference(ret: *mut RegionPreferenceRecord, icu_locale: *const Locale) {
    // 1. Let region be GetLocaleRegion(locale).
    let country = get_country(icu_locale);
    rt::object!(
        basic_string<i8>,
        region = <basic_string<i8>>::construct_with_s(
            if !country.is_null() { country } else { rt::EMPTY.as_ptr() },
            rt::zeroed!(allocator<i8>)
        )
    );
    // 2. If region is undefined, then
    if <basic_string<i8>>::empty(region) {
        // a. Set region to CanonicalUnicodeSubdivision(locale, "sd").
        {
            rt::temp!(t, basic_string<i8>);
            canonical_unicode_subdivision(t.p(), icu_locale, c"sd".as_ptr());
            <basic_string<i8>>::assign_move(region, t.live());
        }
        // b. If region is undefined, then
        if <basic_string<i8>>::empty(region) {
            // i. Let maximal be the result of the Add Likely Subtags algorithm
            // applied to locale. If an error is signaled, set maximal to locale.
            // ii. Set maximal to CanonicalizeUnicodeLocaleId(maximal).
            let mut status = U_ZERO_ERROR;
            rt::object!(Locale, maximal = construct_copy(icu_locale));
            add_likely_subtags(maximal, &raw mut status);
            if u_failure(status) != 0 {
                assign(maximal, icu_locale);
            }
            // iii. Set region to GetLocaleRegion(maximal).
            let max_country = get_country(maximal);
            <basic_string<i8>>::assign_str_2(
                region,
                if !max_country.is_null() { max_country } else { rt::EMPTY.as_ptr() },
            );
            // iv. If region is undefined, then
            if <basic_string<i8>>::empty(region) {
                // 1. Set region to "001".
                <basic_string<i8>>::assign_str_2(region, c"001".as_ptr());
            }
        }
    }
    // 3. Let regionOverride be CanonicalUnicodeSubdivision(locale, "rg").
    rt::object!(basic_string<i8>, region_override = canonical_unicode_subdivision(icu_locale, c"rg".as_ptr()));
    // 4. Return { [[Region]]: region, [[RegionOverride]]: regionOverride }.
    <basic_string<i8>>::construct_copy(&raw mut (*ret).region, region);
    <basic_string<i8>>::construct_copy(&raw mut (*ret).region_override, region_override);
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
pub unsafe fn apply_region_preference(ret: *mut Locale, icu_locale: *const Locale) {
    rt::object!(RegionPreferenceRecord, pref = region_preference(icu_locale));
    rt::object!(
        basic_string<i8>,
        lookup_region =
            <basic_string<i8>>::construct_copy(if !<basic_string<i8>>::empty(&raw const (*pref).region_override) {
                &raw mut (*pref).region_override
            } else {
                &raw mut (*pref).region
            })
    );
    let mut status = U_ZERO_ERROR;
    rt::local!(res, Locale);
    {
        rt::temp!(t, LocaleBuilder);
        construct_2(t.p());
        build(
            res,
            set_region(set_locale(t.live(), icu_locale), StringPiece::from_string(lookup_region)),
            &raw mut status,
        );
    }
    let _res = rt::guard(res);
    construct_copy(ret, if u_success(status) != 0 { res } else { icu_locale });
}

pub unsafe fn calendars_for_locale(
    isolate: *mut Isolate,
    icu_locale: *const Locale,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    get_keyword_values_from_locale_calendar(
        isolate,
        c"calendar".as_ptr(),
        c"ca".as_ptr(),
        icu_locale,
        None,
        commonly_used,
        sort,
    )
}

impl JSLocale {
    pub unsafe fn get_calendars(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        rt::object!(
            Locale,
            icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        {
            rt::temp!(t, Locale);
            apply_region_preference(t.p(), icu_locale);
            calendars_for_locale(isolate, t.live(), true, false)
        }
    }
}

impl Intl {
    pub unsafe fn available_calendars(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
        rt::object!(
            Locale,
            icu_locale = construct_with_language(
                c"und".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>()
            )
        );
        calendars_for_locale(isolate, icu_locale, false, true)
    }
}

impl JSLocale {
    pub unsafe fn get_collations(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        rt::object!(
            Locale,
            icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        get_keyword_values_from_locale_collator(
            isolate,
            c"collations".as_ptr(),
            c"co".as_ptr(),
            icu_locale,
            Some(Intl::remove_collation),
            true,
            true,
        )
    }

    pub unsafe fn get_hour_cycles(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSArray> {
        // Let preferred be loc.[[HourCycle]].
        // Let locale be loc.[[Locale]].
        rt::object!(
            Locale,
            icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        let factory = Isolate::factory(isolate);
        // Assert: locale matches the unicode_locale_id production.

        // Let list be a List of 1 or more hour cycle identifiers, which must be
        // String values indicating either the 12-hour format ("h11", "h12") or the
        // 24-hour format ("h23", "h24"), sorted in descending preference of those in
        // common use in the locale for date and time formatting.

        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut status = U_ZERO_ERROR;
        let mut ext = rt::room!(basic_string<i8>);
        Locale::get_unicode_keyword_value(
            &raw mut ext,
            icu_locale,
            {
                rt::local!(StringPiece, v = construct_from_str(c"hc".as_ptr()));
                *v
            },
            &raw mut status,
        );
        let _ext = rt::guard(&raw mut ext);
        if !<basic_string<i8>>::empty(&raw const ext) {
            let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str(&raw const ext),
                AllocationType::Young,
            ));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl(str_.deref().base.base),
                DEFAULT_MODE,
            );
            return MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
                factory,
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
        }
        status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrDateTimePatternGenerator,
            generator = {
                rt::temp!(t, Locale);
                apply_region_preference(t.p(), icu_locale);
                UniquePtrDateTimePatternGenerator::with_p(create_instance_3(t.live(), &raw mut status))
            }
        );
        if u_failure(status) != 0 {
            throw_new_error!(isolate);
        }
        let hc = get_default_hour_cycle(generator.arrow(), &raw mut status);
        if u_failure(status) != 0 {
            throw_new_error!(isolate);
        }
        let mut hour_cycle = DirectHandle::<String>::new();
        match hc {
            UDAT_HOUR_CYCLE_11 => {
                hour_cycle =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::h11_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    ));
            }
            UDAT_HOUR_CYCLE_12 => {
                hour_cycle =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::h12_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    ));
            }
            UDAT_HOUR_CYCLE_23 => {
                hour_cycle =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::h23_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    ));
            }
            UDAT_HOUR_CYCLE_24 => {
                hour_cycle =
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::h24_string::<
                        Isolate,
                    >(
                        factory as *mut FactoryBase<Factory>
                    ));
            }
            _ => {}
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(hour_cycle.deref().base.base),
            DEFAULT_MODE,
        );
        MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    pub unsafe fn get_numbering_systems(
        isolate: *mut Isolate,
        locale: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSArray> {
        // Let preferred be loc.[[NumberingSystem]].

        // Let locale be loc.[[Locale]].
        rt::object!(
            Locale,
            icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        let factory = Isolate::factory(isolate);
        // Assert: locale matches the unicode_locale_id production.

        // Let list be a List of 1 or more numbering system identifiers, which must be
        // String values conforming to the type sequence from UTS 35 Unicode Locale
        // Identifier, section 3.2, sorted in descending preference of those in common
        // use in the locale for formatting numeric values.

        // Return CreateArrayFromListAndPreferred( list, preferred ).
        let mut status = U_ZERO_ERROR;
        let fixed_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut numbering_system = rt::room!(basic_string<i8>);
        Locale::get_unicode_keyword_value(
            &raw mut numbering_system,
            icu_locale,
            {
                rt::local!(StringPiece, v = construct_from_str(c"nu".as_ptr()));
                *v
            },
            &raw mut status,
        );
        let _numbering_system = rt::guard(&raw mut numbering_system);
        if <basic_string<i8>>::empty(&raw const numbering_system) {
            {
                rt::temp!(t, basic_string<i8>);
                Intl::get_numbering_system(t.p(), icu_locale);
                <basic_string<i8>>::assign_move(&raw mut numbering_system, t.live());
            }
        }
        let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const numbering_system),
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    pub unsafe fn get_time_zones(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Object> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]])

        // Let locale be loc.[[Locale]].
        rt::object!(
            Locale,
            icu_locale = construct_copy(ManagedPtr::<Locale>::deref(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        let factory = Isolate::factory(isolate);
        // If the unicode_language_id production of locale does not contain the
        // ["-" unicode_region_subtag] sequence, return undefined.
        let region = get_country(icu_locale);
        if region.is_null() || rt::strlen(region) == 0 {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            ));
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
        rt::scoped!(
            UniquePtrStringEnumeration,
            enumeration = UniquePtrStringEnumeration::with_p(create_time_zone_id_enumeration(
                UCAL_ZONE_TYPE_CANONICAL,
                region,
                std::ptr::null::<i32>(),
                &raw mut status
            ))
        );
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_maybe_direct_handle::<JSArray>(Intl::to_js_array(
            isolate,
            &mut rt::scoped(function_24::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            enumeration.get(),
            &mut rt::scoped(<function_3<*const i8>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            true,
        ))
    }

    pub unsafe fn get_text_info(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSObject> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]]).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.

        let factory = Isolate::factory(isolate);
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // Let dir be "ltr".
        let dir: DirectHandle<String> = {
            rt::temp!(t, ManagedPtr<Locale>);
            *t.p() =
                Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(Self::icu_locale(locale.arrow().arrow().arrow()).arrow());
            DirectHandle::<String>::from_handle_internalized_string(
                if is_right_to_left(ManagedPtr::<Locale>::arrow(t.live())) != 0 {
                    FactoryBase::<Factory>::rtl_string::<Isolate>(factory as *mut FactoryBase<Factory>)
                } else {
                    FactoryBase::<Factory>::ltr_string::<Isolate>(factory as *mut FactoryBase<Factory>)
                },
            )
        };
        // Perform ! CreateDataPropertyOrThrow(info, "direction", dir).
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(info), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::direction_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(dir), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, info, factory->direction_string(), dir, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle::from_direct_handle(info)
    }

    pub unsafe fn get_week_info(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<JSObject> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]]).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.
        let factory = Isolate::factory(isolate);
        // Let info be ! ObjectCreate(%Object.prototype%).
        let info = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrCalendar,
            calendar = {
                rt::temp!(t, ManagedPtr<Locale>);
                rt::temp!(t_2, Locale);
                apply_region_preference(
                    t_2.p(),
                    ManagedPtr::<Locale>::deref({
                        *t.p() = Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                            Self::icu_locale(locale.arrow().arrow().arrow()).arrow(),
                        );
                        t.live()
                    }),
                );
                UniquePtrCalendar::with_p(create_instance(t_2.live(), &raw mut status))
            }
        );
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Let fd be the weekday value indicating which day of the week is considered
        // the 'first' day, for calendar purposes, in the locale.
        let fd = weekday_from_e_days_of_week(get_first_day_of_week(calendar.arrow()));
        // Let wi be ! WeekInfoOfLocale(loc).
        // Let we be ! CreateArrayFromList( wi.[[Weekend]] ).
        let mut wi = cast::<Handle<FixedArray>, Handle<FixedArray>, FixedArray, FixedArray>(
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                2,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        let mut length: i32 = 0;
        let mut i: i32 = 1;
        while i <= 7 {
            let day: UCalendarDaysOfWeek = if i == 7 { UCAL_SUNDAY } else { (i + 1) as UCalendarDaysOfWeek };
            let object = calendar.arrow() as *const Calendar;
            if UCAL_WEEKDAY
                != ((**(object as *const *const CalendarVtable)).get_day_of_week_type)(object, day, &raw mut status)
            {
                <TaggedArrayBase<FixedArray, Object>>::set(
                    wi.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    length as u32,
                    Smi::from_int(i),
                );
                length = length.wrapping_add(1);
                check_le_2!(length, 2, c"length <= 2");
            }
            i += 1;
        }
        if length != 2 {
            wi = FixedArray::right_trim_or_empty_handle(isolate, wi, length as u32);
        }
        let we = DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::<FixedArrayBase>::from_handle_fixed_array(wi),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        if u_failure(status) != 0 {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Perform ! CreateDataPropertyOrThrow(info, "firstDay", fd).
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(info), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::first_day_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, fd)), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty( isolate, info, factory->firstDay_string(), factory->NewNumberFromInt(fd), Just(kDontThrow)) .FromJust()");
        // Perform ! CreateDataPropertyOrThrow(info, "weekend", we).
        check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, DirectHandle::<JSReceiver>::from_direct_handle_js_object(info), DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::weekend_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle_js_array(we), just_move::<ShouldThrow>(ShouldThrow::DontThrow))), c"JSReceiver::CreateDataProperty(isolate, info, factory->weekend_string(), we, Just(kDontThrow)) .FromJust()");
        // Return info.
        MaybeDirectHandle::from_direct_handle(info)
    }

    pub unsafe fn language(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::scoped!(
            ManagedPtr<Locale>,
            icu_locale =
                Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(Self::icu_locale(locale.arrow().arrow().arrow()).arrow())
        );
        let mut language = get_language(ManagedPtr::<Locale>::arrow(&raw mut icu_locale));
        if rt::strlen(language) == 0 {
            language = LANGUAGE_UND.p() as *const i8;
        }
        DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            language,
            AllocationType::Young,
        ))
    }
}

pub static LANGUAGE_UND: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"und"));

impl JSLocale {
    pub unsafe fn script(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::scoped!(
            ManagedPtr<Locale>,
            icu_locale =
                Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(Self::icu_locale(locale.arrow().arrow().arrow()).arrow())
        );
        let script = get_script(ManagedPtr::<Locale>::arrow(&raw mut icu_locale));
        if rt::strlen(script) == 0 {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            ));
        }
        DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            script,
            AllocationType::Young,
        ))
    }

    pub unsafe fn variants(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::object!(
            basic_string<i8>,
            variants = <basic_string<i8>>::construct_with_s(
                get_variant(ManagedPtr::<Locale>::arrow(
                    &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                        Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                    ))
                    .0
                )),
                rt::zeroed!(allocator<i8>)
            )
        );
        if <basic_string<i8>>::length(variants) == 0 {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            ));
        }
        // icu::Locale::getVariants() return the variants in upper case characters
        // with '_', we need to convert it to lower case and '-' before return.
        transform_i8_2::<VariantsClosure>(
            <basic_string<i8>>::begin(variants),
            <basic_string<i8>>::end(variants),
            <basic_string<i8>>::begin(variants),
            VariantsClosure { _empty: 0 },
        );
        DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(variants),
            AllocationType::Young,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantsClosure {
    pub _empty: u8,
}

impl VariantsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> i8 {
        if c == b'_' {
            return b'-' as i8;
        }
        tolower(c as i32) as i8
    }
}

impl Call for VariantsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u8) -> i8 { VariantsClosure::call(this, c) }
}

impl JSLocale {
    pub unsafe fn region(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::scoped!(
            ManagedPtr<Locale>,
            icu_locale =
                Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(Self::icu_locale(locale.arrow().arrow().arrow()).arrow())
        );
        let region = get_country(ManagedPtr::<Locale>::arrow(&raw mut icu_locale));
        if rt::strlen(region) == 0 {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            ));
        }
        DirectHandle::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            region,
            AllocationType::Young,
        ))
    }

    pub unsafe fn base_name(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<String> {
        rt::object!(
            Locale,
            icu_locale = create_from_name(get_base_name(ManagedPtr::<Locale>::arrow(
                &mut rt::scoped(Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            )))
        );
        let mut base_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, Maybe<basic_string<i8>>);
            Intl::to_language_tag(t.p(), icu_locale);
            Maybe::<basic_string<i8>>::from_just_mut_string(&raw mut base_name, t.live());
        }
        let _base_name = rt::guard(&raw mut base_name);
        DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const base_name),
            AllocationType::Young,
        ))
    }

    pub unsafe fn calendar(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        unicode_keyword_value(isolate, locale, c"ca".as_ptr())
    }

    pub unsafe fn case_first(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        unicode_keyword_value(isolate, locale, c"kf".as_ptr())
    }

    pub unsafe fn collation(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        unicode_keyword_value(isolate, locale, c"co".as_ptr())
    }

    pub unsafe fn first_day_of_week(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        unicode_keyword_value(isolate, locale, c"fw".as_ptr())
    }

    pub unsafe fn hour_cycle(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        unicode_keyword_value(isolate, locale, c"hc".as_ptr())
    }

    pub unsafe fn numeric(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        let factory = Isolate::factory(isolate);
        rt::scoped!(
            ManagedPtr<Locale>,
            icu_locale =
                Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(Self::icu_locale(locale.arrow().arrow().arrow()).arrow())
        );
        let mut status = U_ZERO_ERROR;
        let mut numeric = rt::room!(basic_string<i8>);
        Locale::get_unicode_keyword_value(
            &raw mut numeric,
            ManagedPtr::<Locale>::arrow(&raw mut icu_locale),
            {
                rt::local!(StringPiece, v = construct_from_str(c"kn".as_ptr()));
                *v
            },
            &raw mut status,
        );
        let _numeric = rt::guard(&raw mut numeric);
        DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
            factory as *mut FactoryBase<Factory>,
            eq_str(&raw const numeric, c"true".as_ptr()),
        ))
    }

    pub unsafe fn numbering_system(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<Object> {
        unicode_keyword_value(isolate, locale, c"nu".as_ptr())
    }

    pub unsafe fn to_string(ret: *mut basic_string<i8>, locale: DirectHandle<Self>) {
        rt::scoped!(
            ManagedPtr<Locale>,
            icu_locale =
                Managed::<Locale>::ptr::<{ ICU_LOCALE_TAG }>(Self::icu_locale(locale.arrow().arrow().arrow()).arrow())
        );
        {
            rt::temp!(t, Maybe<basic_string<i8>>);
            Intl::to_language_tag(t.p(), ManagedPtr::<Locale>::deref(&raw mut icu_locale));
            Maybe::<basic_string<i8>>::from_just_mut_string(ret, t.live());
        }
    }

    pub unsafe fn to_string_isolate(isolate: *mut Isolate, locale: DirectHandle<Self>) -> DirectHandle<String> {
        rt::object!(basic_string<i8>, locale_str = Self::to_string(locale));
        DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(locale_str),
            AllocationType::Young,
        ))
    }
}
