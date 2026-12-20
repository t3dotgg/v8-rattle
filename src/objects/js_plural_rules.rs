// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-inl.h, src/objects/js-plural-rules.cc, src/objects/js-plural-rules.h

use crate::imports::getAvailableLocales_UErrorCode_ref;
use crate::include::v8_maybe::{
    Just_ShouldThrow_148, Maybe_CompactDisplay, Maybe_MatcherOption, Maybe_Notation, Maybe_NumberFormatDigitOptions,
    Maybe_ResolvedLocale, Maybe_vector_string, kNullMaybe, v8_Maybe_Type_49f0e,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_PluralRulesInternal;
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration_vtable;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_SUCCESS, U_ZERO_ERROR};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::LazyInstanceImpl_8e6d;
use crate::src::copies::lib::__algorithm::replace::replace___wrap_iter_i8_ptr_i8;
use crate::src::copies::lib::__memory::unique_ptr::{op_eq_5531, unique_ptr_StringEnumeration};
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Type_6390d, optional_CompactDisplay, optional_Notation};
use crate::src::copies::lib::array::{
    array_CompactDisplay_2, array_Notation_4, array_Type_2, to_array_const_string_view_2, to_array_const_string_view_4,
};
use crate::src::copies::lib::span::{
    __Cr_span_const_Type_cb53b, span_const_CompactDisplay, span_const_Notation, span_const_string_view,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_CppGCManaged_PluralRulesInternal, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSPluralRules, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_String_, Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSPluralRules, MaybeDirectHandle_String_};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_a842e;
use crate::src::objects::casting::{Cast_JSPluralRules_JSObject_Handle, Cast_de5a};
use crate::src::objects::intl_objects::{Intl, Intl_Notation, Intl_ResolvedLocale, intl_compact_display, intl_notation};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules_internal::{ICU4CPluralRulesBackend, PluralRulesInternal};
use crate::src::objects::managed::{CppGCManaged_PluralRulesInternal, CppGCManaged_PluralRulesInternal_Ptr};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{
    CoerceOptionsToObject, GetStringOption_CompactDisplay, GetStringOption_Notation,
    internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_c0f07,
};
use crate::src::objects::tagged::{Tagged_CppGCManaged_PluralRulesInternal, Tagged_Object, Tagged_String_};
use crate::src::objects::tagged_field::{
    TaggedMember_CppGCManaged_PluralRulesInternal, TaggedMember_String_, internal_SmiBitFieldMember_Flags_a8d33,
};

impl JSPluralRules {
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSPluralRules_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSPluralRules_Flags) {
        internal_SmiBitFieldMember_Flags_a8d33::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged_CppGCManaged_PluralRulesInternal {
        Cast_de5a((*this).internal_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_internal(
        this: *mut Self,
        value: Tagged_CppGCManaged_PluralRulesInternal,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_PluralRulesInternal::store(
            &raw mut (*this).internal_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: JSPluralRules_Type) {
        Self::set_flags(this, Self::flags(this).with_type(type_));
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> JSPluralRules_Type { Self::flags(this).type_() }

    pub unsafe fn TypeAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::type_(this) {
            js_plural_rules_type::CARDINAL => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::cardinal_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            js_plural_rules_type::ORDINAL => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::ordinal_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        options_obj: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSPluralRules {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSPluralRules::new_JSPluralRules(DirectHandle_JSPluralRules::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle_JSReceiver::new();
        if !CoerceOptionsToObject(isolate, options_obj, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSPluralRules::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSPluralRules::new();
        }
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        // 7. Let t be ? GetOption(options, "type", "string", « "cardinal",
        // "ordinal" », "cardinal").
        let maybe_type = internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_c0f07(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::type_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"cardinal".as_ptr(), __size_: 8 },
                string_view { __data_: c"ordinal".as_ptr(), __size_: 7 },
            ])),
            __Cr_span_const_Type_cb53b::new_Type_2(&array_Type_2 {
                __elems_: [js_plural_rules_type::CARDINAL, js_plural_rules_type::ORDINAL],
            }),
            __Cr_optional_Type_6390d::new_Type_0(js_plural_rules_type::CARDINAL),
        );
        if maybe_type.IsEmpty() {
            return MaybeDirectHandle_JSPluralRules::new();
        }
        let type_ = v8_Maybe_Type_49f0e::FromJust(&raw const maybe_type);
        let mut notation: Intl_Notation = intl_notation::STANDARD;
        if !Maybe_Notation::To(
            &GetStringOption_Notation(
                isolate,
                options,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::notation_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory)),
                service,
                span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
                    string_view { __data_: c"standard".as_ptr(), __size_: 8 },
                    string_view { __data_: c"scientific".as_ptr(), __size_: 10 },
                    string_view { __data_: c"engineering".as_ptr(), __size_: 11 },
                    string_view { __data_: c"compact".as_ptr(), __size_: 7 },
                ])),
                span_const_Notation::new_Notation_4(&array_Notation_4 {
                    __elems_: [
                        intl_notation::STANDARD,
                        intl_notation::SCIENTIFIC,
                        intl_notation::ENGINEERING,
                        intl_notation::COMPACT,
                    ],
                }),
                optional_Notation::new_Notation_0(intl_notation::STANDARD),
            ),
            &raw mut notation,
        ) {
            return MaybeDirectHandle_JSPluralRules::new_NullMaybeType(kNullMaybe);
        }
        // 10. Set pluralRules.[[Notation]] to notation.
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = GetStringOption_CompactDisplay(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::compactDisplay_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"short".as_ptr(), __size_: 5 },
                string_view { __data_: c"long".as_ptr(), __size_: 4 },
            ])),
            span_const_CompactDisplay::new_CompactDisplay_2(&array_CompactDisplay_2 {
                __elems_: [intl_compact_display::SHORT, intl_compact_display::LONG],
            }),
            optional_CompactDisplay::new_CompactDisplay_0(intl_compact_display::SHORT),
        );
        if maybe_compact_display.IsEmpty() {
            return MaybeDirectHandle_JSPluralRules::new();
        }
        let compact_display = Maybe_CompactDisplay::FromJust(&raw const maybe_compact_display);
        // 11. Let r be ResolveLocale(%PluralRules%.[[AvailableLocales]],
        // requestedLocales, opt, %PluralRules%.[[RelevantExtensionKeys]],
        // localeData).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::large_temp!(t_1, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_82420(t_2.p());
                    t_2.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_1.live(), r)
        } {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSPluralRules::new_NullMaybeType(kNullMaybe);
        }
        let locale_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const (*r).locale),
            allocation_type::kYoung,
        ));
        // 11. Perform ? SetNumberFormatDigitOptions(pluralRules, options, 0, 3,
        // notation).
        let maybe_digit_options =
            Intl::SetNumberFormatDigitOptions(isolate, options, 0, 3, notation == intl_notation::COMPACT, service);
        if Maybe_NumberFormatDigitOptions::IsEmpty(&raw const maybe_digit_options) {
            return MaybeDirectHandle_JSPluralRules::new();
        }
        let digit_options = Maybe_NumberFormatDigitOptions::FromJust(&raw const maybe_digit_options);
        let mut internal =
            PluralRulesInternal::Create(isolate, r, type_, notation, compact_display, &raw const digit_options);
        let _internal = rt::guard(&raw mut internal);
        if op_eq_5531(internal, std::ptr::null_mut::<rt::c_void>()) {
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
            return MaybeDirectHandle_JSPluralRules::new_NullMaybeType(kNullMaybe);
        }
        let managed_internal = DirectHandle_CppGCManaged_PluralRulesInternal::new_CppGCManaged_PluralRulesInternal(
            CppGCManaged_PluralRulesInternal::Create(
                isolate,
                0,
                shared_ptr_PluralRulesInternal::new_63bb(&raw mut internal),
                allocation_type::kYoung,
            ),
        );
        // Now all properties are ready, so we can allocate the result object.
        let plural_rules = DirectHandle_JSPluralRules::new_JSPluralRules(Cast_JSPluralRules_JSObject_Handle(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_flags(plural_rules.op_arrow().op_arrow().op_arrow(), JSPluralRules_Flags::new(0));
        // 8. Set pluralRules.[[Type]] to t.
        Self::set_type(plural_rules.op_arrow().op_arrow().op_arrow(), type_);
        // 12. Set pluralRules.[[Locale]] to the value of r.[[locale]].
        Self::set_locale(plural_rules.op_arrow().op_arrow().op_arrow(), locale_str.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_internal(
            plural_rules.op_arrow().op_arrow().op_arrow(),
            managed_internal.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // 13. Return pluralRules.
        MaybeDirectHandle_JSPluralRules::new_JSPluralRules(plural_rules)
    }

    pub unsafe fn ResolvePlural(
        isolate: *mut Isolate,
        plural_rules: DirectHandle_JSPluralRules,
        number: f64,
    ) -> MaybeDirectHandle_String_ {
        let mut internal = CppGCManaged_PluralRulesInternal::ptr(
            Self::internal(plural_rules.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let this_1 = CppGCManaged_PluralRulesInternal_Ptr::op_arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::Select(this_1 as *const ICU4CPluralRulesBackend, isolate, number)
    }

    pub unsafe fn ResolvePluralRange(
        isolate: *mut Isolate,
        plural_rules: DirectHandle_JSPluralRules,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle_String_ {
        let mut internal = CppGCManaged_PluralRulesInternal::ptr(
            Self::internal(plural_rules.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let this_1 = CppGCManaged_PluralRulesInternal_Ptr::op_arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::SelectRange(
            this_1 as *const ICU4CPluralRulesBackend,
            isolate,
            Self::locale(plural_rules.op_arrow().op_arrow().op_arrow()),
            x,
            y,
        )
    }
}

pub unsafe fn CreateDataPropertyForOptions(
    isolate: *mut Isolate,
    options: DirectHandle_JSObject,
    value: DirectHandle_Object,
    key: *const i8,
) {
    let key_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        key,
        allocation_type::kYoung,
    ));
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    let maybe = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
        DirectHandle_Name::new_String__DirectHandle_String_(key_str),
        value,
        Just_ShouldThrow_148(kDontThrow),
    );
}

impl JSPluralRules {
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        plural_rules: DirectHandle_JSPluralRules,
    ) -> DirectHandle_JSObject {
        let options = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale_value = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::locale(plural_rules.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle_Object::new_String__DirectHandle_String_(locale_value),
            c"locale".as_ptr(),
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle_Object::new_String_(Self::TypeAsString(
                plural_rules.op_arrow().op_arrow().op_arrow(),
                isolate,
            )),
            c"type".as_ptr(),
        );
        let mut internal = CppGCManaged_PluralRulesInternal::ptr(
            Self::internal(plural_rules.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let this_1 = CppGCManaged_PluralRulesInternal_Ptr::op_arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::PopulateResolvedOptions(this_1 as *const ICU4CPluralRulesBackend, isolate, options);
        options
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PluralRulesAvailableLocales {
    pub set_: set_string,
}

impl PluralRulesAvailableLocales {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_string::__Cr_ctor_82420(&raw mut (*this).set_);
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut locales = unique_ptr_StringEnumeration::new_65b6(getAvailableLocales_UErrorCode_ref(&raw mut status));
        let _locales = rt::guard(&raw mut locales);
        let mut len: i32 = 0;
        let mut locale: *const i8 = std::ptr::null::<i8>();
        while !({
            let this_1 = locales.op_arrow();
            locale =
                ((**(this_1 as *const *const StringEnumeration_vtable)).next)(this_1, &raw mut len, &raw mut status);
            locale
        })
        .is_null()
            && U_SUCCESS(status) != 0
        {
            let mut str_ = rt::room!(string);
            string::ctor_0(&raw mut str_, locale, rt::zeroed!(allocator_i8));
            let _str = rt::guard(&raw mut str_);
            if len > 3 {
                replace___wrap_iter_i8_ptr_i8(
                    string::begin(&raw mut str_),
                    string::end(&raw mut str_),
                    &(b'_' as i8),
                    &(b'-' as i8),
                );
            }
            set_string::__Cr_insert_string_ref_2a76d(&raw mut (*this).set_, &raw mut str_);
        }
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl JSPluralRules {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        PluralRulesAvailableLocales::Get(LazyInstanceImpl_8e6d::Pointer(
            JSPluralRules_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSPluralRules_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_8e6d> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPluralRules {
    pub base: JSObject,
    pub locale_: TaggedMember_String_,
    pub flags_: internal_SmiBitFieldMember_Flags_a8d33,
    pub internal_: TaggedMember_CppGCManaged_PluralRulesInternal,
}

// [[Type]] is one of the values "cardinal" or "ordinal",
// identifying the plural rules used.
pub type JSPluralRules_Type = i32;
pub mod js_plural_rules_type {
    pub const CARDINAL: i32 = 0;
    pub const ORDINAL: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPluralRules_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_a842e,
}

impl JSPluralRules_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_a842e::new(p1) } }

    #[inline]
    pub unsafe fn type_(self) -> JSPluralRules_Type { self.base.get_BitField_Type_0_1() }

    #[inline]
    pub unsafe fn with_type(self, value: JSPluralRules_Type) -> Self { self.base.with_BitField_Type_0_1(value) }
}

impl JSPluralRules {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
