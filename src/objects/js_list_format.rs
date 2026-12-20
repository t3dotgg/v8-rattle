// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-list-format-inl.h, src/objects/js-list-format.cc, src/objects/js-list-format.h

use crate::imports::{
    constrain_category, construct_6, construct_copy, create_instance_u_list_formatter_type, format_strings_to_value,
};
use crate::include::v8_internal::ICU_LIST_FORMATTER_TAG;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_2};
use crate::lib::array::{array, to_array_3};
use crate::lib::functional::{function_4, function_49, function_50};
use crate::lib::memory::{UniquePtrListFormatter, eq_x, shared_ptr, shared_ptr_shared_ptr_default_delete};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValueVtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::{FormattedList, ListFormatter};
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_LIST;
use crate::lib::third_party::icu::source::i18n::unicode::ulistformatter::{
    ULISTFMT_ELEMENT_FIELD, ULISTFMT_LITERAL_FIELD, ULISTFMT_TYPE_AND, ULISTFMT_TYPE_OR, ULISTFMT_TYPE_UNITS,
    ULISTFMT_WIDTH_NARROW, ULISTFMT_WIDTH_SHORT, ULISTFMT_WIDTH_WIDE, UListFormatterField, UListFormatterType,
    UListFormatterWidth,
};
use crate::lib::vector::{VectorStringAllocator, VectorUnicodeString};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BitFieldJSListFormatStyle, BitFieldJSListFormatType};
use crate::src::base::lazy_instance::LazyInstanceImplCheckListPattern;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return, throw_new_error_2};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{AvailableLocales, Intl, Key, MatcherOption, Path, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_display_names::Make;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{
    get_options_object, get_string_option_string_view_js_list_format_style,
    get_string_option_string_view_js_list_format_type,
};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSListFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_formatter: TaggedMember<Foreign>,
    pub flags: SmiBitFieldMember<JSListFormatFlags>,
}

/// Style: identifying the relative time format style used.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSListFormatStyle {
    /// Everything spelled out.
    LONG,
    /// Abbreviations used when possible.
    SHORT,
    /// Use the shortest possible form.
    NARROW,
}

/// Type: identifying the list of types used.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSListFormatType {
    /// for "and"-based lists (e.g., "A, B and C")
    CONJUNCTION,
    /// for "or"-based lists (e.g., "A, B or C"),
    DISJUNCTION,
    /// for lists of values with units (e.g., "5 pounds, 12 ounces").
    UNIT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSListFormatFlags {
    pub base: BitFieldGroup<JSListFormatFlags, u32>,
}

impl JSListFormatFlags {
    #[inline]
    pub unsafe fn style(self) -> JSListFormatStyle { self.base.get::<JSListFormatStyle, 0, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_style(self, value: JSListFormatStyle) -> Self {
        self.base.with::<JSListFormatStyle, 0, 2, { BitFieldJSListFormatStyle::MASK_JS_LIST_FORMAT_STYLE }, 0, 0, 0, 0>(
            value,
        )
    }

    #[inline]
    pub unsafe fn type_(self) -> JSListFormatType { self.base.get::<JSListFormatType, 2, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_type(self, value: JSListFormatType) -> Self {
        self.base
            .with::<JSListFormatType, 2, 2, { BitFieldJSListFormatType::MASK_JS_LIST_FORMAT_TYPE }, 0, 0, 0, 0>(value)
    }
}

impl JSListFormatStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn style(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSListFormatType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn type_(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSListFormatFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSListFormatFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSListFormatFlags::new(p1) }
}

impl JSListFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// ListFormat accessors.
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_formatter(this: *const Self) -> Tagged<Managed<ListFormatter>> {
        cast::<Tagged<Foreign>, Tagged<Managed<ListFormatter>>, Managed<ListFormatter>, Foreign>(
            (*this).icu_formatter.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_formatter(this: *mut Self, value: Tagged<Managed<ListFormatter>>, mode: WriteBarrierMode) {
        <TaggedMember<Foreign>>::store(
            &raw mut (*this).icu_formatter,
            &raw mut (*this).base.base.base,
            <Tagged<Foreign>>::from_tagged::<Managed<ListFormatter>>(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSListFormatFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSListFormatFlags) {
        SmiBitFieldMember::<JSListFormatFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_style(this: *mut Self, style: JSListFormatStyle) {
        Self::set_flags(this, Self::flags(this).with_style(style));
    }

    #[inline]
    pub unsafe fn style(this: *const Self) -> JSListFormatStyle { Self::flags(this).style() }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: JSListFormatType) {
        Self::set_flags(this, Self::flags(this).with_type(type_));
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> JSListFormatType { Self::flags(this).type_() }
}

pub unsafe fn get_icu_width(style: JSListFormatStyle) -> UListFormatterWidth {
    match style {
        JSListFormatStyle::LONG => ULISTFMT_WIDTH_WIDE,
        JSListFormatStyle::SHORT => ULISTFMT_WIDTH_SHORT,
        JSListFormatStyle::NARROW => ULISTFMT_WIDTH_NARROW,
    }
}

pub unsafe fn get_icu_type(type_: JSListFormatType) -> UListFormatterType {
    match type_ {
        JSListFormatType::CONJUNCTION => ULISTFMT_TYPE_AND,
        JSListFormatType::DISJUNCTION => ULISTFMT_TYPE_OR,
        JSListFormatType::UNIT => ULISTFMT_TYPE_UNITS,
    }
}

impl JSListFormat {
    /// Creates relative time format object with properties derived from input
    /// locales and options.
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::from_direct_handle(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle::<JSReceiver>::new();
        // 4. Let options be GetOptionsObject(_options_).
        if !get_options_object(isolate, input_options, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Note: No need to create a record. It's not observable.
        // 6. Let opt be a new Record.

        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        // 10. Let r be ResolveLocale(%ListFormat%.[[AvailableLocales]],
        // requestedLocales, opt, undefined, localeData).
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, SetStringString);
            rt::temp!(t_2, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_2.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct(t.p());
                    t.live()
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
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let locale_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const (*r).locale),
            AllocationType::Young,
        ));
        // 12. Let t be GetOption(options, "type", "string", «"conjunction",
        //    "disjunction", "unit"», "conjunction").
        let maybe_type = get_string_option_string_view_js_list_format_type(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"conjunction".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"disjunction".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unit".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSListFormatType, *const JSListFormatType>::from_array_arr::<3>(&array::<JSListFormatType, 3> {
                __elems: [JSListFormatType::CONJUNCTION, JSListFormatType::DISJUNCTION, JSListFormatType::UNIT],
            }),
            optional::<JSListFormatType>::from_v(JSListFormatType::CONJUNCTION),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_enum = Maybe::<JSListFormatType>::from_just(&raw const maybe_type);
        // 14. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = get_string_option_string_view_js_list_format_style(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"narrow".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSListFormatStyle, *const JSListFormatStyle>::from_array_arr::<3>(&array::<JSListFormatStyle, 3> {
                __elems: [JSListFormatStyle::LONG, JSListFormatStyle::SHORT, JSListFormatStyle::NARROW],
            }),
            optional::<JSListFormatStyle>::from_v(JSListFormatStyle::LONG),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style_enum = Maybe::<JSListFormatStyle>::from_just(&raw const maybe_style);
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            shared_ptr<ListFormatter>,
            formatter = <shared_ptr<ListFormatter>>::with_p::<
                UniquePtrListFormatter,
                ListFormatter,
                shared_ptr_shared_ptr_default_delete<ListFormatter, ListFormatter>,
            >(create_instance_u_list_formatter_type(
                icu_locale,
                get_icu_type(type_enum),
                get_icu_width(style_enum),
                &raw mut status
            ))
        );
        if u_failure(status) != 0 || eq_x::<ListFormatter>(formatter, std::ptr::null_mut::<rt::c_void>()) {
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
        let managed_formatter = Managed::<ListFormatter>::from(
            isolate,
            0,
            <shared_ptr<ListFormatter>>::new_move(&raw mut formatter),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let list_format = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
        ));
        Self::set_flags(list_format.arrow().arrow().arrow(), JSListFormatFlags::new(0));
        Self::set_icu_formatter(
            list_format.arrow().arrow().arrow(),
            managed_formatter.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 11. Set listFormat.[[Locale]] to r.[[Locale]].
        Self::set_locale(
            list_format.arrow().arrow().arrow(),
            locale_str.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 13. Set listFormat.[[Type]] to t.
        Self::set_type(list_format.arrow().arrow().arrow(), type_enum);
        // 15. Set listFormat.[[Style]] to s.
        Self::set_style(list_format.arrow().arrow().arrow(), style_enum);
        MaybeDirectHandle::from_direct_handle(list_format)
    }
}

impl Make for JSListFormat {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSListFormat> {
        JSListFormat::make(isolate, map, locales, input_options, service)
    }
}

impl JSListFormat {
    /// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
    pub unsafe fn resolved_options(isolate: *mut Isolate, format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // 5.  For each row of Table 1, except the header row, do
        //  Table 1: Resolved Options of ListFormat Instances
        //  Internal Slot    Property
        //  [[Locale]]       "locale"
        //  [[Type]]         "type"
        //  [[Style]]        "style"
        let locale = DirectHandle::<String>::with_object(Self::locale(format.arrow().arrow().arrow()), isolate);
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::locale_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(locale),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_string(Self::type_as_string(format.arrow().arrow().arrow(), isolate)),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_string(Self::style_as_string(format.arrow().arrow().arrow(), isolate)),
            NONE,
        );
        // 6. Return options.
        result
    }

    pub unsafe fn style_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::style(this) {
            JSListFormatStyle::LONG => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::long_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            JSListFormatStyle::SHORT => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            JSListFormatStyle::NARROW => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::narrow_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
        }
    }

    pub unsafe fn type_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::type_(this) {
            JSListFormatType::CONJUNCTION => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::conjunction_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            JSListFormatType::DISJUNCTION => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::disjunction_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            JSListFormatType::UNIT => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::unit_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
        }
    }
}

/// Extract String from FixedArray into array of UnicodeString
pub unsafe fn to_unicode_string_array(
    ret: *mut Maybe<VectorUnicodeString>,
    isolate: *mut Isolate,
    array: DirectHandle<FixedArray>,
) {
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        array.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    rt::scoped!(VectorUnicodeString, result = VectorUnicodeString::new());
    for i in 0..length {
        let item = Handle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            isolate,
        );
        let mut item_str = cast::<Handle<Object>, Handle<String>, String, Object>(item);
        if !String::is_flat(item_str.arrow().arrow()) {
            item_str = String::flatten_isolate_string_handle(isolate, item_str, AllocationType::Young);
        }
        {
            rt::temp!(t, UnicodeString);
            Intl::to_icu_unicode_string(t.p(), isolate, DirectHandle::<String>::from_handle(item_str), 0);
            VectorUnicodeString::push_back_move_unicode_string(&raw mut result, t.live());
        }
    }
    just_2::<VectorUnicodeString>(ret, &raw const result);
}

pub unsafe fn format_list_common<T: Copy>(
    isolate: *mut Isolate,
    format: DirectHandle<JSListFormat>,
    list: DirectHandle<FixedArray>,
    format_to_result: *const function_4<*mut Isolate, *const FormattedValue, MaybeDirectHandle<T>>,
) -> MaybeDirectHandle<T> {
    rt::object!(Maybe<VectorUnicodeString>, maybe_array = to_unicode_string_array(isolate, list));
    if Maybe::<VectorUnicodeString>::is_empty_2(maybe_array) {
        return MaybeDirectHandle::<T>::from_direct_handle(DirectHandle::<T>::new());
    }
    let mut array = rt::room!(VectorUnicodeString);
    Maybe::<VectorUnicodeString>::from_just_2(&raw mut array, maybe_array);
    let _array = rt::guard(&raw mut array);
    rt::scoped!(
        ManagedPtr<ListFormatter>,
        formatter = Managed::<ListFormatter>::ptr::<{ ICU_LIST_FORMATTER_TAG }>(
            JSListFormat::icu_formatter(format.arrow().arrow().arrow()).arrow()
        )
    );
    let mut status = U_ZERO_ERROR;
    rt::object!(
        FormattedList,
        formatted = format_strings_to_value(
            ManagedPtr::<ListFormatter>::arrow(&raw mut formatter),
            VectorUnicodeString::data(&raw mut array),
            VectorUnicodeString::size(&raw const array) as i32,
            &raw mut status
        )
    );
    if u_failure(status) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    function_4::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<T>>::call_2(
        format_to_result,
        isolate,
        formatted as *const FormattedValue,
    )
}

pub unsafe fn icu_field_id_to_type(isolate: *mut Isolate, field_id: i32) -> DirectHandle<String> {
    match field_id as UListFormatterField {
        ULISTFMT_LITERAL_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::literal_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        ULISTFMT_ELEMENT_FIELD => DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::element_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
        _ => unreachable!(),
    }
}

/// A helper function to convert the FormattedList to a
/// MaybeHandle<JSArray> for the implementation of formatToParts.
pub unsafe fn formatted_list_to_js_array(
    isolate: *mut Isolate,
    formatted: *const FormattedValue,
) -> MaybeDirectHandle<JSArray> {
    let array = DirectHandle::<JSArray>::from_handle(Factory::new_js_array(
        Isolate::factory(isolate),
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::object!(ConstrainedFieldPosition, cfpos = construct_6());
    constrain_category(cfpos, UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((**(formatted as *const *const FormattedValueVtable)).to_string)(string, formatted, &raw mut status);
    let _string = rt::guard(string);
    let mut substring = DirectHandle::<String>::new();
    while ((**(formatted as *const *const FormattedValueVtable)).next_position)(formatted, cfpos, &raw mut status) != 0
        && u_success(status) != 0
    {
        if !Intl::to_string_with_begin(
            isolate,
            string,
            ConstrainedFieldPosition::get_start(cfpos),
            ConstrainedFieldPosition::get_limit(cfpos),
        )
        .to(&raw mut substring)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        Intl::add_element(
            isolate,
            array,
            index as u32,
            icu_field_id_to_type(isolate, ConstrainedFieldPosition::get_field(cfpos)),
            substring,
        );
        index = index.wrapping_add(1);
    }
    if u_failure(status) != 0 {
        throw_new_error_2!(isolate);
    }
    JSObject::validate_elements(isolate, <Tagged<JSObject>>::from_tagged::<JSArray>(array.deref()));
    MaybeDirectHandle::from_direct_handle(array)
}

impl JSListFormat {
    /// https://tc39.es/ecma402/#sec-formatlist
    pub unsafe fn format_list(
        isolate: *mut Isolate,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<String> {
        rt::temp!(t, function_50);
        function_50::construct_2::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>>(
            t.p(),
            Some(Intl::formatted_to_string),
        );
        format_list_common::<String>(isolate, format, list, t.live())
    }

    /// ecma42 https://tc39.es/ecma262/#sec-formatlisttoparts
    pub unsafe fn format_list_to_parts(
        isolate: *mut Isolate,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<JSArray> {
        rt::temp!(t, function_49);
        function_49::construct_2::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>>(
            t.p(),
            Some(formatted_list_to_js_array),
        );
        format_list_common::<JSArray>(isolate, format, list, t.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckListPattern {
    pub _empty: u8,
}

impl CheckListPattern {
    #[inline]
    pub unsafe fn key() -> *const i8 { c"listPattern".as_ptr() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

impl Key for CheckListPattern {
    #[inline(always)]
    unsafe fn key() -> *const i8 { CheckListPattern::key() }
}

impl Path for CheckListPattern {
    #[inline(always)]
    unsafe fn path() -> *const i8 { CheckListPattern::path() }
}

impl JSListFormat {
    pub unsafe fn get_available_locales() -> *const SetStringString {
        AvailableLocales::<CheckListPattern>::get(LazyInstanceImplCheckListPattern::pointer::<24>(
            AVAILABLE_LOCALES.p(),
        ))
    }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckListPattern> = rt::Global::zeroed();
