// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-inl.h, src/objects/js-plural-rules.cc, src/objects/js-plural-rules.h

use crate::imports::get_available_locales_u_error_code;
use crate::include::v8_maybe::{Maybe, just};
use crate::lib::algorithm::replace;
use crate::lib::array::{array, to_array_2, to_array_4};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_success};
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitField;
use crate::src::base::lazy_instance::{DefaultConstructTrait, LazyInstanceImpl};
use crate::src::builtins::builtins_intl::Make;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{CompactDisplay, Intl, IntlNotation, ResolvedLocale};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules_internal::{ICU4CPluralRulesBackend, PluralRulesInternal};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{coerce_options_to_object, get_string_option_string_view};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPluralRules {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSPluralRulesFlags>,
    pub internal: TaggedMember<CppGCManaged<PluralRulesInternal>>,
}

rt::derives!(JSPluralRules, base: JSObject);

/// [[Type]] is one of the values "cardinal" or "ordinal",
/// identifying the plural rules used.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSPluralRulesType {
    CARDINAL,
    ORDINAL,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPluralRulesFlags {
    pub base: BitFieldGroup<JSPluralRulesFlags, u32>,
}

rt::derives!(JSPluralRulesFlags, base: BitFieldGroup<JSPluralRulesFlags, u32>);

impl JSPluralRulesFlags {
    #[inline]
    pub unsafe fn type_(self) -> JSPluralRulesType { self.get::<JSPluralRulesType, 0, 1, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_type(self, value: JSPluralRulesType) -> Self {
        self.with::<JSPluralRulesType, 0, 1, { <BitField<JSPluralRulesType, 0, 1>>::MASK_JS_PLURAL_RULES_TYPE }, 0, 0, 0, 0>(value)
    }
}

impl JSPluralRulesType {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CARDINAL as i32 || number > Self::ORDINAL as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSPluralRulesFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSPluralRulesFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSPluralRules {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSPluralRulesFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSPluralRulesFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn internal(&self) -> Tagged<CppGCManaged<PluralRulesInternal>> {
        cast::<CppGCManaged<PluralRulesInternal>, CppGCManaged<PluralRulesInternal>, _, _>(self.internal.load())
    }

    #[inline]
    pub unsafe fn set_internal(&self, value: Tagged<CppGCManaged<PluralRulesInternal>>, mode: WriteBarrierMode) {
        self.internal.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_type(&self, type_: JSPluralRulesType) {
        // DCHECK(Flags::TypeBit::is_valid(type));
        self.set_flags(self.flags().with_type(type_));
    }

    #[inline]
    pub unsafe fn type_(&self) -> JSPluralRulesType { self.flags().type_() }

    pub unsafe fn type_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.type_() {
            JSPluralRulesType::CARDINAL => Handle_2::<String>::from_handle(isolate.factory().cardinal_string()),
            JSPluralRulesType::ORDINAL => Handle_2::<String>::from_handle(isolate.factory().ordinal_string()),
        }
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(options.p(), coerce_options_to_object(isolate, options_obj, service));
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = maybe_locale_matcher.from_just();
        // 7. Let t be ? GetOption(options, "type", "string", « "cardinal",
        // "ordinal" », "cardinal").
        let maybe_type = get_string_option_string_view::<JSPluralRulesType>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().type_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"cardinal"),
                string_view::of(c"ordinal"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSPluralRulesType, 2> {
                __elems: [JSPluralRulesType::CARDINAL, JSPluralRulesType::ORDINAL],
            })),
            optional_2::from_value(JSPluralRulesType::CARDINAL),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_ = maybe_type.from_just();
        let mut notation = IntlNotation::STANDARD;
        // 9. Let notation be ? GetOption(options, "notation", "string", «
        // "standard", "scientific",  "engineering", "compact" », "standard").
        assign_return_on_exception!(
            notation.p(),
            get_string_option_string_view::<IntlNotation>(
                isolate,
                options,
                DirectHandle::from_handle_internalized_string(isolate.factory().notation_string()),
                service,
                span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                    string_view::of(c"standard"),
                    string_view::of(c"scientific"),
                    string_view::of(c"engineering"),
                    string_view::of(c"compact")
                ])))),
                span::from_array(Ptr::to(&mut array::<IntlNotation, 4> {
                    __elems: [
                        IntlNotation::STANDARD,
                        IntlNotation::SCIENTIFIC,
                        IntlNotation::ENGINEERING,
                        IntlNotation::COMPACT
                    ]
                })),
                optional_2::from_value(IntlNotation::STANDARD)
            )
        );
        // 10. Set pluralRules.[[Notation]] to notation.
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = get_string_option_string_view::<CompactDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().compact_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"short"),
                string_view::of(c"long"),
            ])))),
            span::from_array(Ptr::to(&mut array::<CompactDisplay, 2> {
                __elems: [CompactDisplay::SHORT, CompactDisplay::LONG],
            })),
            optional_2::from_value(CompactDisplay::SHORT),
        );
        maybe_return!(maybe_compact_display, MaybeDirectHandle::<Self>::new());
        let compact_display = maybe_compact_display.from_just();
        // Note: The spec says we should do resolve_locale after performing
        // set_number_format_digit_options but we need the locale to create all
        // the ICU data structures.
        //
        // This isn't observable so we aren't violating the spec.

        // 11. Let r be ResolveLocale(%PluralRules%.[[AvailableLocales]],
        // requestedLocales, opt, %PluralRules%.[[RelevantExtensionKeys]],
        // localeData).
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
        // 11. Perform ? SetNumberFormatDigitOptions(pluralRules, options, 0, 3,
        // notation).
        let maybe_digit_options = Intl::set_number_format_digit_options(
            isolate,
            options,
            0,
            3,
            matches!(notation, IntlNotation::COMPACT),
            service,
        );
        if maybe_digit_options.is_empty_2() {
            return MaybeDirectHandle::<Self>::new();
        }
        let digit_options = maybe_digit_options.from_just_2();
        rt::scoped!(unique_ptr<PluralRulesInternal, default_delete<PluralRulesInternal>>, internal = PluralRulesInternal::create(isolate, r, type_, notation, compact_display, digit_options.p()));
        if eq_unique_ptr(internal, Ptr::null()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        let managed_internal = <DirectHandle<CppGCManaged<PluralRulesInternal>>>::from_handle(CppGCManaged::<
            PluralRulesInternal,
        >::create(
            isolate,
            0,
            shared_ptr::from_unique_ptr(internal.p()),
            AllocationType::Young,
        ));
        // Now all properties are ready, so we can allocate the result object.
        let plural_rules = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        plural_rules.set_flags(JSPluralRulesFlags::new(0));
        // 8. Set pluralRules.[[Type]] to t.
        plural_rules.set_type(type_);
        // 12. Set pluralRules.[[Locale]] to the value of r.[[locale]].
        plural_rules.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        plural_rules.set_internal(managed_internal.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // 13. Return pluralRules.
        MaybeDirectHandle::from_direct_handle(plural_rules)
    }
}

rt::forward!(JSPluralRules as Make: make(isolate: Ptr<Isolate>, map: DirectHandle<Map>, locales: DirectHandle<Object, Handle<Object>>, options_obj: DirectHandle<Object, Handle<Object>>, service: Ptr<i8>) -> MaybeDirectHandle<JSPluralRules> = Self::make);

impl JSPluralRules {
    pub unsafe fn resolve_plural(
        isolate: Ptr<Isolate>,
        plural_rules: DirectHandle<Self>,
        number: f64,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<PluralRulesInternal>,
            internal = plural_rules.internal().ptr::<{ TypeIdForManaged::<PluralRulesInternal>::VALUE as u32 }>()
        );
        // DCHECK_NOT_NULL(internal.raw());
        internal.arrow_mut().cast::<ICU4CPluralRulesBackend>().select(isolate, number)
    }

    pub unsafe fn resolve_plural_range(
        isolate: Ptr<Isolate>,
        plural_rules: DirectHandle<Self>,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<PluralRulesInternal>,
            internal = plural_rules.internal().ptr::<{ TypeIdForManaged::<PluralRulesInternal>::VALUE as u32 }>()
        );
        // DCHECK_NOT_NULL(internal.raw());
        internal.arrow_mut().cast::<ICU4CPluralRulesBackend>().select_range(isolate, plural_rules.locale(), x, y)
    }
}

pub unsafe fn create_data_property_for_options(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSObject>,
    value: DirectHandle<Object, Handle<Object>>,
    key: Ptr<i8>,
) {
    let key_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(key, AllocationType::Young),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::from_direct_handle_js_object(options),
        DirectHandle::from_direct_handle(key_str),
        value,
        just(ShouldThrow::DontThrow),
    );
    // DCHECK(maybe.from_just());
}

impl JSPluralRules {
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, plural_rules: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let options = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale_value = <DirectHandle<String>>::with_object(plural_rules.locale(), isolate);
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::from_direct_handle(locale_value),
            c"locale".p(),
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::from_handle_string(plural_rules.type_as_string(isolate)),
            c"type".p(),
        );
        rt::scoped!(
            CppGCManagedPtr<PluralRulesInternal>,
            internal = plural_rules.internal().ptr::<{ TypeIdForManaged::<PluralRulesInternal>::VALUE as u32 }>()
        );
        // DCHECK_NOT_NULL(internal.raw());
        internal.arrow_mut().cast::<ICU4CPluralRulesBackend>().populate_resolved_options(isolate, options);
        options
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesAvailableLocales {
    pub set: SetStringString,
}

impl PluralRulesAvailableLocales {
    #[inline]
    pub unsafe fn construct(&self) {
        self.set.construct();
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, locales = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(get_available_locales_u_error_code(status.p().raw()))));
        rt::dcheck!(u_success(status) != 0);
        let mut len: i32 = 0;
        let mut locale: Ptr<i8> = Ptr::null();
        while !({
            let object = locales.arrow();
            locale = Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).next)(
                object.raw(),
                len.p().raw(),
                status.p().raw(),
            ));
            locale
        })
        .is_null()
            && u_success(status) != 0
        {
            rt::scoped!(string, str_ = string::with_value(locale, rt::zeroed!(allocator<i8>)));
            if len > 3 {
                replace(str_.begin_mut(), str_.end_mut(), Ptr::to(&mut (b'_' as i8)), Ptr::to(&mut (b'-' as i8)));
            }
            self.set.insert_move_2(str_.p());
        }
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<SetStringString> { self.set.p() }
}

impl JSPluralRules {
    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { AVAILABLE_LOCALES.p().pointer::<24>().get() }
}

pub static AVAILABLE_LOCALES: rt::Global<
    LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>>,
> = rt::Global::zeroed();
