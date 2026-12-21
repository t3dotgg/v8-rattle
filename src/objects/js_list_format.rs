// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-list-format-inl.h, src/objects/js-list-format.cc, src/objects/js-list-format.h

use crate::imports::{
    constrain_category, construct_6, construct_copy, create_instance_u_list_formatter_type, format_strings_to_value,
};
use crate::include::v8_maybe::{Maybe, just_copy_3};
use crate::lib::array::{array, to_array_3};
use crate::lib::functional::function_4;
use crate::lib::memory::{allocator, eq_value_ptrrtcvoid, shared_ptr, shared_ptr_shared_ptr_default_delete};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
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
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitField;
use crate::src::base::lazy_instance::LazyInstanceImplCheckListPattern;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins_intl::Make;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::intl_objects::{Intl, Key, Path, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{get_options_object, get_string_option_string_view};
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSListFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_formatter: TaggedMember<Foreign>,
    pub flags: SmiBitFieldMember<JSListFormatFlags>,
}

rt::derives!(JSListFormat, base: JSObject);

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

rt::derives!(JSListFormatFlags, base: BitFieldGroup<JSListFormatFlags, u32>);

impl JSListFormatFlags {
    #[inline]
    pub unsafe fn style(self) -> JSListFormatStyle { self.get::<JSListFormatStyle, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_style(self, value: JSListFormatStyle) -> Self {
        self.with::<JSListFormatStyle, 0, 2, { <BitField<JSListFormatStyle, 0, 2>>::MASK_JS_LIST_FORMAT_STYLE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn type_(self) -> JSListFormatType { self.get::<JSListFormatType, 2, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_type(self, value: JSListFormatType) -> Self {
        self.with::<JSListFormatType, 2, 2, { <BitField<JSListFormatType, 2, 2>>::MASK_JS_LIST_FORMAT_TYPE }, 0, 0, 0, 0>(value)
    }
}

impl JSListFormatStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::LONG as i32 || number > Self::NARROW as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSListFormatType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CONJUNCTION as i32 || number > Self::UNIT as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSListFormatFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSListFormatFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSListFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// ListFormat accessors.
    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn icu_formatter(&self) -> Tagged<Managed<ListFormatter>> {
        cast::<Managed<ListFormatter>, Foreign, _, _>(self.icu_formatter.load())
    }

    #[inline]
    pub unsafe fn set_icu_formatter(&self, value: Tagged<Managed<ListFormatter>>, mode: WriteBarrierMode) {
        self.icu_formatter.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSListFormatFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSListFormatFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn set_style(&self, style: JSListFormatStyle) {
        // DCHECK(Flags::StyleBits::is_valid(style));
        self.set_flags(self.flags().with_style(style));
    }

    #[inline]
    pub unsafe fn style(&self) -> JSListFormatStyle { self.flags().style() }

    #[inline]
    pub unsafe fn set_type(&self, type_: JSListFormatType) {
        // DCHECK(Flags::TypeBits::is_valid(type));
        self.set_flags(self.flags().with_type(type_));
    }

    #[inline]
    pub unsafe fn type_(&self) -> JSListFormatType { self.flags().type_() }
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
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        input_options: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        let mut options = <DirectHandle<JSReceiver>>::new();
        // 4. Let options be GetOptionsObject(_options_).
        assign_return_on_exception!(options.p(), get_options_object(isolate, input_options, service));
        // Note: No need to create a record. It's not observable.
        // 6. Let opt be a new Record.

        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = maybe_locale_matcher.from_just();
        // 10. Let r be ResolveLocale(%ListFormat%.[[AvailableLocales]],
        // requestedLocales, opt, undefined, localeData).
        rt::object!(r = ResolvedLocale::construct());
        if {
            let a = Self::get_available_locales();
            rt::object!(t = SetStringString::construct());
            rt::object!(
                Maybe<ResolvedLocale>,
                t_2 = Intl::resolve_locale(isolate, a, requested_locales.p(), matcher, t)
            );
            !t_2.to_resolved_locale(r)
        } {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let locale_str = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(r.locale.c_str(), AllocationType::Young),
        );
        // 12. Let t be GetOption(options, "type", "string", «"conjunction",
        //    "disjunction", "unit"», "conjunction").
        let maybe_type = get_string_option_string_view::<JSListFormatType>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().type_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"conjunction"),
                string_view::of(c"disjunction"),
                string_view::of(c"unit"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSListFormatType, 3> {
                __elems: [JSListFormatType::CONJUNCTION, JSListFormatType::DISJUNCTION, JSListFormatType::UNIT],
            })),
            optional_2::from_value(JSListFormatType::CONJUNCTION),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_enum = maybe_type.from_just();
        // 14. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = get_string_option_string_view::<JSListFormatStyle>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().style_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"long"),
                string_view::of(c"short"),
                string_view::of(c"narrow"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSListFormatStyle, 3> {
                __elems: [JSListFormatStyle::LONG, JSListFormatStyle::SHORT, JSListFormatStyle::NARROW],
            })),
            optional_2::from_value(JSListFormatStyle::LONG),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style_enum = maybe_style.from_just();
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            shared_ptr<ListFormatter>,
            formatter = <shared_ptr<ListFormatter>>::with_ptr::<
                shared_ptr_shared_ptr_default_delete<ListFormatter, ListFormatter>,
            >(Ptr::new(create_instance_u_list_formatter_type(
                icu_locale.raw(),
                get_icu_type(type_enum),
                get_icu_width(style_enum),
                status.p().raw()
            )))
        );
        if u_failure(status) != 0 || eq_value_ptrrtcvoid(formatter, Ptr::null()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let managed_formatter =
            Managed::<ListFormatter>::from(isolate, 0, shared_ptr::new_move(formatter.p()), AllocationType::Young);
        // Now all properties are ready, so we can allocate the result object.
        let list_format = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        list_format.set_flags(JSListFormatFlags::new(0));
        list_format.set_icu_formatter(managed_formatter.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 11. Set listFormat.[[Locale]] to r.[[Locale]].
        list_format.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 13. Set listFormat.[[Type]] to t.
        list_format.set_type(type_enum);
        // 15. Set listFormat.[[Style]] to s.
        list_format.set_style(style_enum);
        MaybeDirectHandle::from_direct_handle(list_format)
    }
}

rt::forward!(JSListFormat as Make: make(isolate: Ptr<Isolate>, map: DirectHandle<Map>, locales: DirectHandle<Object, Handle<Object>>, input_options: DirectHandle<Object, Handle<Object>>, service: Ptr<i8>) -> MaybeDirectHandle<JSListFormat> = Self::make);

impl JSListFormat {
    /// https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, format: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = isolate.factory();
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        // 5.  For each row of Table 1, except the header row, do
        //  Table 1: Resolved Options of ListFormat Instances
        //  Internal Slot    Property
        //  [[Locale]]       "locale"
        //  [[Type]]         "type"
        //  [[Style]]        "style"
        let locale = <DirectHandle<String>>::with_object(format.locale(), isolate);
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.locale_string()),
            DirectHandle::from_direct_handle(locale),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.type_string()),
            DirectHandle::from_handle_string(format.type_as_string(isolate)),
            NONE,
        );
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.style_string()),
            DirectHandle::from_handle_string(format.style_as_string(isolate)),
            NONE,
        );
        // 6. Return options.
        result
    }

    pub unsafe fn style_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.style() {
            JSListFormatStyle::LONG => Handle_2::<String>::from_handle(isolate.factory().long_string()),
            JSListFormatStyle::SHORT => Handle_2::<String>::from_handle(isolate.factory().short_string()),
            JSListFormatStyle::NARROW => Handle_2::<String>::from_handle(isolate.factory().narrow_string()),
        }
    }

    pub unsafe fn type_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.type_() {
            JSListFormatType::CONJUNCTION => Handle_2::<String>::from_handle(isolate.factory().conjunction_string()),
            JSListFormatType::DISJUNCTION => Handle_2::<String>::from_handle(isolate.factory().disjunction_string()),
            JSListFormatType::UNIT => Handle_2::<String>::from_handle(isolate.factory().unit_string()),
        }
    }
}

/// Extract String from FixedArray into array of UnicodeString
pub unsafe fn to_unicode_string_array(
    ret: Ptr<Maybe<vector<UnicodeString, allocator<UnicodeString>>>>,
    isolate: Ptr<Isolate>,
    array: DirectHandle<FixedArray>,
) {
    let length = *Ptr::to(&mut array.ulength()).value_move();
    rt::scoped!(vector<UnicodeString, allocator<UnicodeString>>, result = vector::<UnicodeString, allocator<UnicodeString>>::new());
    for i in 0..length {
        let item = Handle::<Object>::with_object_object(array.get(i), isolate);
        rt::dcheck!(is_string(item.deref_object()));
        let mut item_str = cast::<String, Object, _, Handle_2<String>>(item);
        if !item_str.is_flat() {
            item_str = String::flatten_isolate_string_handle(isolate, item_str, AllocationType::Young);
        }
        rt::object!(
            UnicodeString,
            t = Intl::to_icu_unicode_string(isolate, <DirectHandle<String>>::from_handle(item_str), 0)
        );
        result.push_back_move_6(t);
    }
    just_copy_3(ret, result.p());
}

pub unsafe fn format_list_common<T: Copy>(
    isolate: Ptr<Isolate>,
    format: DirectHandle<JSListFormat>,
    list: DirectHandle<FixedArray>,
    format_to_result: Ptr<function_4<*mut Isolate, *const FormattedValue, MaybeDirectHandle<T>>>,
) -> MaybeDirectHandle<T> {
    // DCHECK(!IsUndefined(*list));
    rt::object!(
        Maybe<vector<UnicodeString, allocator<UnicodeString>>>,
        maybe_array = to_unicode_string_array(isolate, list)
    );
    if maybe_array.is_empty_2() {
        return MaybeDirectHandle::from_direct_handle(<DirectHandle<T>>::new());
    }
    rt::object!(vector<UnicodeString, allocator<UnicodeString>>, mut array = maybe_array.from_just_unicode_string_vector());
    rt::scoped!(ManagedPtr<ListFormatter>, formatter = format.icu_formatter().ptr_list_formatter());
    // DCHECK_NOT_NULL(formatter);
    let mut status = U_ZERO_ERROR;
    rt::local!(formatted, FormattedList);
    format_strings_to_value(
        formatted.raw(),
        formatter.arrow().raw(),
        array.data_mut().raw(),
        array.size() as i32,
        status.p().raw(),
    );
    let _formatted = rt::guard(formatted);
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    format_to_result.call(isolate, formatted.cast())
}

pub unsafe fn icu_field_id_to_type(isolate: Ptr<Isolate>, field_id: i32) -> DirectHandle<String> {
    match field_id as UListFormatterField {
        ULISTFMT_LITERAL_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().literal_string())
        }
        ULISTFMT_ELEMENT_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().element_string())
        }
        _ => unreachable!(),
    }
}

/// A helper function to convert the FormattedList to a
/// MaybeHandle<JSArray> for the implementation of formatToParts.
pub unsafe fn formatted_list_to_js_array(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
) -> MaybeDirectHandle<JSArray> {
    let array = <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::local!(cfpos, ConstrainedFieldPosition);
    construct_6(cfpos.raw());
    let _cfpos = rt::guard(cfpos);
    constrain_category(cfpos.raw(), UFIELD_CATEGORY_LIST as i32);
    let mut index: i32 = 0;
    let mut status = U_ZERO_ERROR;
    rt::local!(string, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedValueVtable>>()).to_string)(string.raw(), formatted.raw(), status.p().raw());
    let _string = rt::guard(string);
    let mut substring = <DirectHandle<String>>::new();
    while ((*formatted.cast::<Ptr<FormattedValueVtable>>()).next_position)(
        formatted.raw(),
        cfpos.raw(),
        status.p().raw(),
    ) != 0
        && u_success(status) != 0
    {
        assign_return_on_exception!(
            substring.p(),
            Intl::to_string_with_begin(isolate, string, cfpos.get_start(), cfpos.get_limit())
        );
        Intl::add_element(isolate, array, index as u32, icu_field_id_to_type(isolate, cfpos.get_field()), substring);
        index = index.wrapping_add(1);
    }
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(array.deref()));
    MaybeDirectHandle::from_direct_handle(array)
}

pub unsafe fn formatted_list_to_js_array_plain(
    p0: *mut Isolate,
    p1: *const FormattedValue,
) -> MaybeDirectHandle<JSArray> {
    formatted_list_to_js_array(Ptr::new(p0), Ptr::new(p1))
}

impl JSListFormat {
    /// https://tc39.es/ecma402/#sec-formatlist
    pub unsafe fn format_list(
        isolate: Ptr<Isolate>,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<String> {
        rt::object!(
            function_4<*mut Isolate, *const FormattedValue, MaybeDirectHandle<String>>,
            t = function_4::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<String>>::construct_2::<
                Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
            >(Some(Intl::formatted_to_string_plain))
        );
        format_list_common(isolate, format, list, t)
    }

    /// ecma42 https://tc39.es/ecma262/#sec-formatlisttoparts
    pub unsafe fn format_list_to_parts(
        isolate: Ptr<Isolate>,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<JSArray> {
        rt::object!(
            function_4<*mut Isolate, *const FormattedValue, MaybeDirectHandle<JSArray>>,
            t = function_4::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<JSArray>>::construct_2::<
                Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
            >(Some(formatted_list_to_js_array_plain))
        );
        format_list_common(isolate, format, list, t)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckListPattern {
    pub _empty: u8,
}

impl CheckListPattern {
    #[inline]
    pub unsafe fn key() -> Ptr<i8> { c"listPattern".p() }

    #[inline]
    pub unsafe fn path() -> Ptr<i8> { Ptr::null() }
}

rt::forward!(CheckListPattern as Key: key() -> Ptr<i8> = Self::key);
rt::forward!(CheckListPattern as Path: path() -> Ptr<i8> = Self::path);

impl JSListFormat {
    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { AVAILABLE_LOCALES.p().pointer::<24>().get() }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckListPattern> = rt::Global::zeroed();
