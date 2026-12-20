// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-inl.h, src/objects/js-plural-rules.cc, src/objects/js-plural-rules.h

use crate::experimental::redline::base::json_parser::Construct;
use crate::imports::get_available_locales_u_error_code;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::lib::algorithm::replace;
use crate::lib::array::{array, to_array_2, to_array_4};
use crate::lib::memory::{
    UniquePtrPluralRulesInternal, UniquePtrStringEnumeration, allocator, default_delete, eq_unique_ptr, shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumerationVtable;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_success};
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::lazy_instance::LazyInstanceImplPluralRulesAvailableLocales;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{
    CompactDisplay, Intl, IntlNotation, MatcherOption, NumberFormatDigitOptions, ResolvedLocale,
};
use crate::src::objects::js_display_names::Make;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules_internal::{ICU4CPluralRulesBackend, PluralRulesInternal};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_string_option_string_view_compact_display,
    get_string_option_string_view_intl_notation, get_string_option_string_view_js_plural_rules_type,
};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPluralRules {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub flags: SmiBitFieldMember<JSPluralRulesFlags>,
    pub internal: TaggedMember<CppGCManaged<PluralRulesInternal>>,
}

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

impl JSPluralRulesFlags {
    #[inline]
    pub unsafe fn type_(self) -> JSPluralRulesType { self.base.get::<JSPluralRulesType, 0, 1, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_type(self, value: JSPluralRulesType) -> Self { self.base.with_js_plural_rules_type(value) }
}

impl JSPluralRulesType {
    #[inline(always)]
    pub const fn type_(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSPluralRulesFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSPluralRulesFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSPluralRulesFlags::new(p1) }
}

impl JSPluralRules {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged<String> { (*this).locale.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).locale, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSPluralRulesFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSPluralRulesFlags) {
        SmiBitFieldMember::<JSPluralRulesFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged<CppGCManaged<PluralRulesInternal>> {
        cast::<
            Tagged<CppGCManaged<PluralRulesInternal>>,
            Tagged<CppGCManaged<PluralRulesInternal>>,
            CppGCManaged<PluralRulesInternal>,
            CppGCManaged<PluralRulesInternal>,
        >((*this).internal.load())
    }

    #[inline]
    pub unsafe fn set_internal(
        this: *mut Self,
        value: Tagged<CppGCManaged<PluralRulesInternal>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<PluralRulesInternal>>>::store(
            &raw mut (*this).internal,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: JSPluralRulesType) {
        Self::set_flags(this, Self::flags(this).with_type(type_));
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> JSPluralRulesType { Self::flags(this).type_() }

    pub unsafe fn type_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::type_(this) {
            JSPluralRulesType::CARDINAL => {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::cardinal_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
            JSPluralRulesType::ORDINAL => {
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::ordinal_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ))
            }
        }
    }

    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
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
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !coerce_options_to_object(isolate, options_obj, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        // 7. Let t be ? GetOption(options, "type", "string", « "cardinal",
        // "ordinal" », "cardinal").
        let maybe_type = get_string_option_string_view_js_plural_rules_type(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"cardinal".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ordinal".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSPluralRulesType, *const JSPluralRulesType>::from_array_arr::<2>(&array::<JSPluralRulesType, 2> {
                __elems: [JSPluralRulesType::CARDINAL, JSPluralRulesType::ORDINAL],
            }),
            optional::<JSPluralRulesType>::from_v(JSPluralRulesType::CARDINAL),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_ = Maybe::<JSPluralRulesType>::from_just(&raw const maybe_type);
        let mut notation = IntlNotation::STANDARD;
        // 9. Let notation be ? GetOption(options, "notation", "string", «
        // "standard", "scientific",  "engineering", "compact" », "standard").
        if !Maybe::<IntlNotation>::to(
            &get_string_option_string_view_intl_notation(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::notation_string::<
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
                        __data: c"standard".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"scientific".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"engineering".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"compact".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ])),
                span::<IntlNotation, *const IntlNotation>::from_array_arr::<4>(&array::<IntlNotation, 4> {
                    __elems: [
                        IntlNotation::STANDARD,
                        IntlNotation::SCIENTIFIC,
                        IntlNotation::ENGINEERING,
                        IntlNotation::COMPACT,
                    ],
                }),
                optional::<IntlNotation>::from_v(IntlNotation::STANDARD),
            ),
            &raw mut notation,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Set pluralRules.[[Notation]] to notation.
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = get_string_option_string_view_compact_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::compact_display_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<CompactDisplay, *const CompactDisplay>::from_array_arr::<2>(&array::<CompactDisplay, 2> {
                __elems: [CompactDisplay::SHORT, CompactDisplay::LONG],
            }),
            optional::<CompactDisplay>::from_v(CompactDisplay::SHORT),
        );
        maybe_return!(maybe_compact_display, MaybeDirectHandle::<Self>::new());
        let compact_display = Maybe::<CompactDisplay>::from_just(&raw const maybe_compact_display);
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
        if Maybe::<NumberFormatDigitOptions>::is_empty_2(&raw const maybe_digit_options) {
            return MaybeDirectHandle::<Self>::new();
        }
        let digit_options = Maybe::<NumberFormatDigitOptions>::from_just_3(&raw const maybe_digit_options);
        rt::scoped!(
            UniquePtrPluralRulesInternal,
            internal =
                PluralRulesInternal::create(isolate, r, type_, notation, compact_display, &raw const digit_options)
        );
        if eq_unique_ptr::<PluralRulesInternal, default_delete<PluralRulesInternal>>(
            internal,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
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
        let managed_internal = DirectHandle::<CppGCManaged<PluralRulesInternal>>::from_handle(CppGCManaged::<
            PluralRulesInternal,
        >::create(
            isolate,
            0,
            <shared_ptr<PluralRulesInternal>>::from_unique_ptr(&raw mut internal),
            AllocationType::Young,
        ));
        // Now all properties are ready, so we can allocate the result object.
        let plural_rules = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
        ));
        Self::set_flags(plural_rules.arrow().arrow().arrow(), JSPluralRulesFlags::new(0));
        // 8. Set pluralRules.[[Type]] to t.
        Self::set_type(plural_rules.arrow().arrow().arrow(), type_);
        // 12. Set pluralRules.[[Locale]] to the value of r.[[locale]].
        Self::set_locale(
            plural_rules.arrow().arrow().arrow(),
            locale_str.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_internal(
            plural_rules.arrow().arrow().arrow(),
            managed_internal.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 13. Return pluralRules.
        MaybeDirectHandle::from_direct_handle(plural_rules)
    }
}

impl Make for JSPluralRules {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSPluralRules> {
        JSPluralRules::make(isolate, map, locales, options_obj, service)
    }
}

impl JSPluralRules {
    pub unsafe fn resolve_plural(
        isolate: *mut Isolate,
        plural_rules: DirectHandle<Self>,
        number: f64,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<PluralRulesInternal>,
            internal = CppGCManaged::<PluralRulesInternal>::ptr::<
                { TypeIdForManaged::<PluralRulesInternal>::VALUE as u32 },
            >(Self::internal(plural_rules.arrow().arrow().arrow()).arrow())
        );
        let object = CppGCManagedPtr::<PluralRulesInternal>::arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::select(object as *const ICU4CPluralRulesBackend, isolate, number)
    }

    pub unsafe fn resolve_plural_range(
        isolate: *mut Isolate,
        plural_rules: DirectHandle<Self>,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(
            CppGCManagedPtr<PluralRulesInternal>,
            internal = CppGCManaged::<PluralRulesInternal>::ptr::<
                { TypeIdForManaged::<PluralRulesInternal>::VALUE as u32 },
            >(Self::internal(plural_rules.arrow().arrow().arrow()).arrow())
        );
        let object = CppGCManagedPtr::<PluralRulesInternal>::arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::select_range(
            object as *const ICU4CPluralRulesBackend,
            isolate,
            Self::locale(plural_rules.arrow().arrow().arrow()),
            x,
            y,
        )
    }
}

pub unsafe fn create_data_property_for_options(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    value: DirectHandle<Object>,
    key: *const i8,
) {
    let key_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        key,
        AllocationType::Young,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::create_data_property(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
        DirectHandle::<Name>::from_direct_handle(key_str),
        value,
        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
    );
}

impl JSPluralRules {
    pub unsafe fn resolved_options(isolate: *mut Isolate, plural_rules: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale_value =
            DirectHandle::<String>::with_object(Self::locale(plural_rules.arrow().arrow().arrow()), isolate);
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::<Object>::from_direct_handle(locale_value),
            c"locale".as_ptr(),
        );
        create_data_property_for_options(
            isolate,
            options,
            DirectHandle::<Object>::from_handle_string(Self::type_as_string(
                plural_rules.arrow().arrow().arrow(),
                isolate,
            )),
            c"type".as_ptr(),
        );
        rt::scoped!(
            CppGCManagedPtr<PluralRulesInternal>,
            internal = CppGCManaged::<PluralRulesInternal>::ptr::<
                { TypeIdForManaged::<PluralRulesInternal>::VALUE as u32 },
            >(Self::internal(plural_rules.arrow().arrow().arrow()).arrow())
        );
        let object = CppGCManagedPtr::<PluralRulesInternal>::arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::populate_resolved_options(object as *const ICU4CPluralRulesBackend, isolate, options);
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
    pub unsafe fn construct(this: *mut Self) {
        SetStringString::construct(&raw mut (*this).set);
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrStringEnumeration,
            locales = UniquePtrStringEnumeration::with_p(get_available_locales_u_error_code(&raw mut status))
        );
        let mut len: i32 = 0;
        let mut locale: *const i8 = std::ptr::null::<i8>();
        while !({
            let object = locales.arrow();
            locale =
                ((**(object as *const *const StringEnumerationVtable)).next)(object, &raw mut len, &raw mut status);
            locale
        })
        .is_null()
            && u_success(status) != 0
        {
            rt::object!(
                basic_string<i8>,
                str_ = <basic_string<i8>>::construct_with_s(locale, rt::zeroed!(allocator<i8>))
            );
            if len > 3 {
                replace(<basic_string<i8>>::begin(str_), <basic_string<i8>>::end(str_), &(b'_' as i8), &(b'-' as i8));
            }
            SetStringString::insert_move(&raw mut (*this).set, str_);
        }
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const SetStringString { &raw const (*this).set }
}

impl Construct for PluralRulesAvailableLocales {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { PluralRulesAvailableLocales::construct(this) }
}

impl JSPluralRules {
    pub unsafe fn get_available_locales() -> *const SetStringString {
        PluralRulesAvailableLocales::get(LazyInstanceImplPluralRulesAvailableLocales::pointer::<24>(
            AVAILABLE_LOCALES.p(),
        ))
    }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplPluralRulesAvailableLocales> = rt::Global::zeroed();
