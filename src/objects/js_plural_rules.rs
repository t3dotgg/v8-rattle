// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-plural-rules-inl.h, src/objects/js-plural-rules.cc, src/objects/js-plural-rules.h

use crate::imports::getAvailableLocales_UErrorCode_ref;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::replace::replace;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_StringEnumeration};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration_vtable;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_SUCCESS, U_ZERO_ERROR};
use crate::src::base::bit_field::{BitField_DisposableStackState_0_1, base_kShift_185f4};
use crate::src::base::lazy_instance::LazyInstanceImpl_8e6d;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::array::{to_array_const_string_view_2, to_array_const_string_view_4};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::intl_objects::{
    Intl, Intl_NumberFormatDigitOptions, Intl_ResolvedLocale, intl_compact_display, intl_notation,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules_internal::{ICU4CPluralRulesBackend, PluralRulesInternal};
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{CoerceOptionsToObject, GetStringOption_span_const_string_view};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    Tagged_CppGCManaged_PluralRulesInternal, Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_CppGCManaged_PluralRulesInternal, TaggedMember_String_,
};

impl JSPluralRules {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).locale_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_locale(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).locale_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSPluralRules_Flags { (*this).flags_.internal_load_const_b535c() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSPluralRules_Flags) {
        SmiBitFieldMember::<JSPluralRules_Flags>::internal_store_Flags_afc3f(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged_CppGCManaged_PluralRulesInternal {
        internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManaged<PluralRulesInternal>, CppGCManaged<PluralRulesInternal>>(
            (*this).internal_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_internal(
        this: *mut Self,
        value: Tagged_CppGCManaged_PluralRulesInternal,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_PluralRulesInternal::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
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

    pub unsafe fn TypeAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::type_(this) {
            js_plural_rules_type::CARDINAL => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_cardinal_string_7c3bb(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_plural_rules_type::ORDINAL => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_ordinal_string_05f36(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 2. Set options to ? CoerceOptionsToObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        if !CoerceOptionsToObject(isolate, options_obj, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 6. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        // 7. Let t be ? GetOption(options, "type", "string", « "cardinal",
        // "ordinal" », "cardinal").
        let maybe_type = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"cardinal".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ordinal".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [js_plural_rules_type::CARDINAL, js_plural_rules_type::ORDINAL],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_plural_rules_type::CARDINAL),
        );
        if maybe_type.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let type_ = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_type);
        let mut notation = intl_notation::STANDARD;
        // 9. Let notation be ? GetOption(options, "notation", "string", «
        // "standard", "scientific",  "engineering", "compact" », "standard").
        if !Maybe::<i32>::v8_To_T_const_78c1d(
            &GetStringOption_span_const_string_view(
                isolate,
                options,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_notation_string_43281(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                service,
                span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"standard".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"scientific".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"engineering".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"compact".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ])),
                __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                    __elems_: [
                        intl_notation::STANDARD,
                        intl_notation::SCIENTIFIC,
                        intl_notation::ENGINEERING,
                        intl_notation::COMPACT,
                    ],
                }),
                __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_notation::STANDARD),
            ),
            &raw mut notation,
        ) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 10. Set pluralRules.[[Notation]] to notation.
        // 28. Let compactDisplay be ? GetOption(options, "compactDisplay",
        // "string", « "short", "long" »,  "short").
        let maybe_compact_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_compactDisplay_string_1f4ca(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [intl_compact_display::SHORT, intl_compact_display::LONG],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(intl_compact_display::SHORT),
        );
        if maybe_compact_display.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let compact_display = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_compact_display);
        // Note: The spec says we should do ResolveLocale after performing
        // SetNumberFormatDigitOptions but we need the locale to create all
        // the ICU data structures.
        //
        // This isn't observable so we aren't violating the spec.

        // 11. Let r be ResolveLocale(%PluralRules%.[[AvailableLocales]],
        // requestedLocales, opt, %PluralRules%.[[RelevantExtensionKeys]],
        // localeData).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::temp!(t_1, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::ctor(t_2.p());
                    t_2.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_1.live(), r)
        } {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_2), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let locale_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(&raw const (*r).locale),
                allocation_type::kYoung,
            ),
        );
        // 11. Perform ? SetNumberFormatDigitOptions(pluralRules, options, 0, 3,
        // notation).
        let maybe_digit_options =
            Intl::SetNumberFormatDigitOptions(isolate, options, 0, 3, notation == intl_notation::COMPACT, service);
        if Maybe::<Intl_NumberFormatDigitOptions>::v8_IsEmpty_const_0dcf9(&raw const maybe_digit_options) {
            return MaybeDirectHandle::<Self>::new();
        }
        let digit_options =
            Maybe::<Intl_NumberFormatDigitOptions>::v8_FromJust_const_4ae7b(&raw const maybe_digit_options);
        let mut internal =
            PluralRulesInternal::Create(isolate, r, type_, notation, compact_display, &raw const digit_options);
        let _internal = rt::guard(&raw mut internal);
        if op_eq::<PluralRulesInternal, __Cr_default_delete_b7b17<PluralRulesInternal>>(
            internal,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate_3), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let managed_internal = DirectHandle::<CppGCManaged<PluralRulesInternal>>::internal_new_T_674_f08ef(
            CppGCManaged::<PluralRulesInternal>::Create_shared_ptr_PluralRulesInternal(
                isolate,
                0,
                shared_ptr::<PluralRulesInternal, *mut PluralRulesInternal>::new_63bb(&raw mut internal),
                allocation_type::kYoung,
            ),
        );
        // Now all properties are ready, so we can allocate the result object.
        let plural_rules =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(
            plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSPluralRules_Flags::new(0),
        );
        // 8. Set pluralRules.[[Type]] to t.
        Self::set_type(plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow(), type_);
        // 12. Set pluralRules.[[Locale]] to the value of r.[[locale]].
        Self::set_locale(
            plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_internal(
            plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_internal.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // 13. Return pluralRules.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(plural_rules)
    }

    pub unsafe fn ResolvePlural(
        isolate: *mut Isolate,
        plural_rules: DirectHandle<Self>,
        number: f64,
    ) -> MaybeDirectHandle<String_> {
        let mut internal = CppGCManaged::<PluralRulesInternal>::ptr::<
            { TypeIdForManaged::<PluralRulesInternal>::internal_value_85b6d },
        >(
            Self::internal(plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let this_1 = CppGCManaged_Ptr::<PluralRulesInternal>::op_arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::Select(this_1 as *const ICU4CPluralRulesBackend, isolate, number)
    }

    pub unsafe fn ResolvePluralRange(
        isolate: *mut Isolate,
        plural_rules: DirectHandle<Self>,
        x: f64,
        y: f64,
    ) -> MaybeDirectHandle<String_> {
        let mut internal = CppGCManaged::<PluralRulesInternal>::ptr::<
            { TypeIdForManaged::<PluralRulesInternal>::internal_value_85b6d },
        >(
            Self::internal(plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let this_1 = CppGCManaged_Ptr::<PluralRulesInternal>::op_arrow(&raw mut internal) as *const PluralRulesInternal;
        ICU4CPluralRulesBackend::SelectRange(
            this_1 as *const ICU4CPluralRulesBackend,
            isolate,
            Self::locale(plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            x,
            y,
        )
    }
}

pub unsafe fn CreateDataPropertyForOptions(
    isolate: *mut Isolate,
    options: DirectHandle<JSObject>,
    value: DirectHandle<Object>,
    key: *const i8,
) {
    let key_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            key,
            allocation_type::kYoung,
        ),
    );
    // This is a brand new JSObject that shouldn't already have the same
    // key so this shouldn't fail.
    JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
        DirectHandle::<Name>::new_T_669::<String_>(key_str),
        value,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
    );
}

impl JSPluralRules {
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, plural_rules: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale_value = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle::<Object>::new_T_669::<String_>(locale_value),
            c"locale".as_ptr(),
        );
        CreateDataPropertyForOptions(
            isolate,
            options,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Self::TypeAsString(
                plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
            )),
            c"type".as_ptr(),
        );
        let mut internal = CppGCManaged::<PluralRulesInternal>::ptr::<
            { TypeIdForManaged::<PluralRulesInternal>::internal_value_85b6d },
        >(
            Self::internal(plural_rules.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let this_1 = CppGCManaged_Ptr::<PluralRulesInternal>::op_arrow(&raw mut internal) as *const PluralRulesInternal;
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
        set_string::ctor(&raw mut (*this).set_);
        let mut status = U_ZERO_ERROR;
        let mut locales = unique_ptr_StringEnumeration::new_165(getAvailableLocales_UErrorCode_ref(&raw mut status));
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
            rt::local!(str_, string);
            string::ctor_0(str_, locale, rt::zeroed!(allocator<i8>));
            let _str = rt::guard(str_);
            if len > 3 {
                replace(string::__Cr_begin_97e26(str_), string::end(str_), &(b'_' as i8), &(b'-' as i8));
            }
            set_string::__Cr_insert_string_ref_2a76d(&raw mut (*this).set_, str_);
        }
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const set_string { &raw const (*this).set_ }
}

impl JSPluralRules {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        PluralRulesAvailableLocales::Get(LazyInstanceImpl_8e6d::base_Pointer_2d794(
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
    pub flags_: SmiBitFieldMember<JSPluralRules_Flags>,
    pub internal_: TaggedMember_CppGCManaged_PluralRulesInternal,
}

/// [[Type]] is one of the values "cardinal" or "ordinal",
/// identifying the plural rules used.
pub type JSPluralRules_Type = i32;
pub mod js_plural_rules_type {
    pub const CARDINAL: i32 = 0;
    pub const ORDINAL: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPluralRules_Flags {
    pub base: BitFieldGroup<JSPluralRules_Flags, u32>,
}

impl JSPluralRules_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn type_(self) -> JSPluralRules_Type {
        self.base.internal_get_const_64_83e79::<0, 1, { BitField_DisposableStackState_0_1::base_kMask_e6112 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_type(self, value: JSPluralRules_Type) -> Self { self.base.with_BitField_Type_0_1(value) }
}

impl JSPluralRules {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
