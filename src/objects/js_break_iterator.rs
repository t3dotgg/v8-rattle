// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-break-iterator-inl.h, src/objects/js-break-iterator.cc, src/objects/js-break-iterator.h

use crate::imports::{
    createCharacterInstance, createLineInstance, createSentenceInstance, createWordInstance,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_i8_ptr_e511e,
};
use crate::include::v8_maybe::{
    Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_vector_string, kNullMaybe, v8_Maybe_Type_9cb81,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{make_shared_74c5, shared_ptr_IcuBreakIteratorWithText};
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NONE, UBRK_WORD_NONE_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_ZERO_ERROR};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::unique_ptr::{op_eq_BreakIterator_ecd9, unique_ptr_BreakIterator};
use crate::src::copies::lib::__optional::optional::__Cr_optional_Type_13f6f;
use crate::src::copies::lib::array::{array_Type_4, to_array_const_string_view_4};
use crate::src::copies::lib::span::{__Cr_span_const_Type_fab96, span_const_string_view};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_JSV8BreakIterator,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, DirectHandle_c2b5,
    Handle_InternalizedString,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSV8BreakIterator;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_3d28, Cast_882c};
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl, Intl_ResolvedLocale};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::{CppGCManaged_IcuBreakIteratorWithText, CppGCManaged_IcuBreakIteratorWithText_Ptr};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_9b098;
use crate::src::objects::property_details::NONE;
use crate::src::objects::tagged::{Tagged_99ae, Tagged_Object, Tagged_String_, Tagged_Union_Undefined_JSFunction};
use crate::src::objects::tagged_field::{TaggedMember_String_, TaggedMember_Union_Undefined_JSFunction, TaggedMember_e0a6};
use crate::src::roots::roots::ReadOnlyRoots;

impl JSV8BreakIterator {
    #[inline]
    pub unsafe fn locale(this: *const Self) -> Tagged_String_ { (*this).locale_.load() }

    #[inline]
    pub unsafe fn set_locale(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).locale_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn icu_iterator_with_text(this: *const Self) -> Tagged_99ae {
        Cast_882c((*this).icu_iterator_with_text_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(this: *mut Self, value: Tagged_99ae, mode: WriteBarrierMode) {
        TaggedMember_e0a6::store(
            &raw mut (*this).icu_iterator_with_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_adopt_text(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_adopt_text_.load()
    }

    #[inline]
    pub unsafe fn set_bound_adopt_text(
        this: *mut Self,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_JSFunction::store(
            &raw mut (*this).bound_adopt_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_first(this: *const Self) -> Tagged_Union_Undefined_JSFunction { (*this).bound_first_.load() }

    #[inline]
    pub unsafe fn set_bound_first(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::store(
            &raw mut (*this).bound_first_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_next(this: *const Self) -> Tagged_Union_Undefined_JSFunction { (*this).bound_next_.load() }

    #[inline]
    pub unsafe fn set_bound_next(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::store(
            &raw mut (*this).bound_next_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_current(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_current_.load()
    }

    #[inline]
    pub unsafe fn set_bound_current(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::store(
            &raw mut (*this).bound_current_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_break_type(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_break_type_.load()
    }

    #[inline]
    pub unsafe fn set_bound_break_type(
        this: *mut Self,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_JSFunction::store(
            &raw mut (*this).bound_break_type_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        options_obj: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSV8BreakIterator {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSV8BreakIterator::new();
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle_JSReceiver::new();
        if IsUndefined(options_obj.op_deref()) {
            options = DirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        } else if !Object::ToObject_Object_DirectHandle(isolate, options_obj, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSV8BreakIterator::new_NullMaybeType(kNullMaybe);
        }
        // Extract locale string
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSV8BreakIterator::new();
        }
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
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
            return MaybeDirectHandle_JSV8BreakIterator::new_NullMaybeType(kNullMaybe);
        }
        // Extract type from options
        let maybe_type = internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_9b098(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::type_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_4(&to_array_const_string_view_4(&[
                string_view { __data_: c"word".as_ptr(), __size_: 4 },
                string_view { __data_: c"character".as_ptr(), __size_: 9 },
                string_view { __data_: c"sentence".as_ptr(), __size_: 8 },
                string_view { __data_: c"line".as_ptr(), __size_: 4 },
            ])),
            __Cr_span_const_Type_fab96::new_Type_4(&array_Type_4 {
                __elems_: [
                    jsv8_break_iterator_new_type::WORD,
                    jsv8_break_iterator_new_type::CHARACTER,
                    jsv8_break_iterator_new_type::SENTENCE,
                    jsv8_break_iterator_new_type::LINE,
                ],
            }),
            __Cr_optional_Type_13f6f::new_Type_0(jsv8_break_iterator_new_type::WORD),
        );
        if maybe_type.IsEmpty() {
            return MaybeDirectHandle_JSV8BreakIterator::new();
        }
        let type_enum = v8_Maybe_Type_9cb81::FromJust(&raw const maybe_type);
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        // Construct break_iterator using icu_locale and type
        let mut status: UErrorCode = U_ZERO_ERROR;
        let mut break_iterator =
            unique_ptr_BreakIterator::new_default_delete_BreakIterator_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        let _break_iterator = rt::guard(&raw mut break_iterator);
        match type_enum {
            jsv8_break_iterator_new_type::CHARACTER => {
                unique_ptr_BreakIterator::reset(
                    &raw mut break_iterator,
                    createCharacterInstance(icu_locale, &raw mut status),
                );
            }
            jsv8_break_iterator_new_type::SENTENCE => {
                unique_ptr_BreakIterator::reset(
                    &raw mut break_iterator,
                    createSentenceInstance(icu_locale, &raw mut status),
                );
            }
            jsv8_break_iterator_new_type::LINE => {
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBreakIteratorTypeLine);
                unique_ptr_BreakIterator::reset(
                    &raw mut break_iterator,
                    createLineInstance(icu_locale, &raw mut status),
                );
            }
            _ => {
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBreakIteratorTypeWord);
                unique_ptr_BreakIterator::reset(
                    &raw mut break_iterator,
                    createWordInstance(icu_locale, &raw mut status),
                );
            }
        }
        // Error handling for break_iterator
        if U_FAILURE(status) != 0 || op_eq_BreakIterator_ecd9(break_iterator, std::ptr::null_mut::<rt::c_void>()) {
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
            return MaybeDirectHandle_JSV8BreakIterator::new_NullMaybeType(kNullMaybe);
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBreakIterator);
        // Construct the managed holder; initially the string is null
        let mut iterator_with_text = make_shared_74c5(&raw mut break_iterator);
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let managed = DirectHandle_c2b5::new_4863(CppGCManaged_IcuBreakIteratorWithText::Create(
            isolate,
            0,
            shared_ptr_IcuBreakIteratorWithText::__Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_3dc82(
                &raw mut iterator_with_text,
            ),
            allocation_type::kYoung,
        ));
        let locale_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const (*r).locale),
            allocation_type::kYoung,
        ));
        // Now all properties are ready, so we can allocate the result object.
        let break_iterator_holder = DirectHandle_JSV8BreakIterator::new_JSV8BreakIterator(Cast_3d28(
            Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_locale(
            break_iterator_holder.op_arrow().op_arrow().op_arrow(),
            locale_str.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_iterator_with_text(
            break_iterator_holder.op_arrow().op_arrow().op_arrow(),
            managed.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle_JSV8BreakIterator::new_JSV8BreakIterator(break_iterator_holder)
    }
}

// Extract type from options
pub type JSV8BreakIterator_New_Type = i32;
pub mod jsv8_break_iterator_new_type {
    pub const CHARACTER: i32 = 0;
    pub const WORD: i32 = 1;
    pub const SENTENCE: i32 = 2;
    pub const LINE: i32 = 3;
}

impl JSV8BreakIterator {
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        break_iterator: DirectHandle_JSV8BreakIterator,
    ) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        let as_string = JSV8BreakIterator_ResolvedOptions_Lambda { isolate };
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Self::locale(break_iterator.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(locale),
            NONE,
        );
        let string = DirectHandle_String_::new_InternalizedString(JSV8BreakIterator_ResolvedOptions_Lambda::call(
            &raw const as_string,
            IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(
                &mut rt::scoped(CppGCManaged_IcuBreakIteratorWithText::ptr(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            )),
        ));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::type_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(string),
            NONE,
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSV8BreakIterator_ResolvedOptions_Lambda {
    pub isolate: *mut Isolate,
}

impl JSV8BreakIterator_ResolvedOptions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, break_iterator: *mut BreakIterator) -> Handle_InternalizedString {
        // We need to clone a copy of break iterator because we need to setText to
        // it.
        let mut cloned_break_iterator =
            unique_ptr_BreakIterator::new_default_delete_BreakIterator_0_BreakIterator_ptr(((**(break_iterator
                as *const *const BreakIterator_vtable))
                .clone)(
                break_iterator
            ));
        let _cloned_break_iterator = rt::guard(&raw mut cloned_break_iterator);
        // Use a magic string "He is." to call next().
        //  character type: will return 1 for "H"
        //  word type: will return 2 for "He"
        //  line type: will return 3 for "He "
        //  sentence type: will return 6 for "He is."
        rt::large!(data, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(data, c"He is.".as_ptr());
        let _data = rt::guard(data);
        let this_1 = cloned_break_iterator.op_arrow();
        ((**(this_1 as *const *const BreakIterator_vtable)).setText)(this_1, data);
        let this_2 = cloned_break_iterator.op_arrow();
        match ((**(this_2 as *const *const BreakIterator_vtable)).next)(this_2) {
            1 => FactoryBase_Factory::character_string(Isolate::factory((*this).isolate) as *mut FactoryBase_Factory),
            2 => FactoryBase_Factory::word_string(Isolate::factory((*this).isolate) as *mut FactoryBase_Factory),
            3 => FactoryBase_Factory::line_string(Isolate::factory((*this).isolate) as *mut FactoryBase_Factory),
            6 => FactoryBase_Factory::sentence_string(Isolate::factory((*this).isolate) as *mut FactoryBase_Factory),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl JSV8BreakIterator {
    pub unsafe fn AdoptText(
        isolate: *mut Isolate,
        break_iterator: DirectHandle_JSV8BreakIterator,
        text: DirectHandle_String_,
    ) {
        IcuBreakIteratorWithText::SetText(
            CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(
                &mut rt::scoped(CppGCManaged_IcuBreakIteratorWithText::ptr(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
                ))
                .0,
            ),
            isolate,
            text,
        );
    }

    pub unsafe fn Current(
        isolate: *mut Isolate,
        break_iterator: DirectHandle_JSV8BreakIterator,
    ) -> DirectHandle_Object {
        rt::temp!(t_2, CppGCManaged_IcuBreakIteratorWithText_Ptr);
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            {
                *t_2.p() = CppGCManaged_IcuBreakIteratorWithText::ptr(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
                );
                let this_1 =
                    IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(t_2.live()))
                        as *const BreakIterator;
                ((**(this_1 as *const *const BreakIterator_vtable)).current)(this_1)
            },
        ))
    }

    pub unsafe fn First(isolate: *mut Isolate, break_iterator: DirectHandle_JSV8BreakIterator) -> DirectHandle_Object {
        rt::temp!(t_2, CppGCManaged_IcuBreakIteratorWithText_Ptr);
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            {
                *t_2.p() = CppGCManaged_IcuBreakIteratorWithText::ptr(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
                );
                let this_1 =
                    IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(t_2.live()));
                ((**(this_1 as *const *const BreakIterator_vtable)).first)(this_1)
            },
        ))
    }

    pub unsafe fn Next(isolate: *mut Isolate, break_iterator: DirectHandle_JSV8BreakIterator) -> DirectHandle_Object {
        rt::temp!(t_2, CppGCManaged_IcuBreakIteratorWithText_Ptr);
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            {
                *t_2.p() = CppGCManaged_IcuBreakIteratorWithText::ptr(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
                );
                let this_1 =
                    IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(t_2.live()));
                ((**(this_1 as *const *const BreakIterator_vtable)).next)(this_1)
            },
        ))
    }

    pub unsafe fn BreakType(isolate: *mut Isolate, break_iterator: DirectHandle_JSV8BreakIterator) -> Tagged_String_ {
        let status: i32 = {
            rt::temp!(t_2, CppGCManaged_IcuBreakIteratorWithText_Ptr);
            *t_2.p() = CppGCManaged_IcuBreakIteratorWithText::ptr(
                Self::icu_iterator_with_text(break_iterator.op_arrow().op_arrow().op_arrow()).op_arrow(),
            );
            let this_1 =
                IcuBreakIteratorWithText::iterator(CppGCManaged_IcuBreakIteratorWithText_Ptr::op_arrow(t_2.live()))
                    as *const BreakIterator;
            ((**(this_1 as *const *const BreakIterator_vtable)).getRuleStatus)(this_1)
        };
        // Keep return values in sync with JavaScript BreakType enum.
        if status >= UBRK_WORD_NONE as i32 && status < UBRK_WORD_NONE_LIMIT as i32 {
            return Tagged_String_::new_ReadOnly_InternalizedString(
                ReadOnlyRoots::new_Isolate_ptr(isolate).none_string(),
            );
        }
        if status >= UBRK_WORD_NUMBER as i32 && status < UBRK_WORD_NUMBER_LIMIT as i32 {
            return Tagged_String_::new_ReadOnly_InternalizedString(
                ReadOnlyRoots::new_Isolate_ptr(isolate).number_string(),
            );
        }
        if status >= UBRK_WORD_LETTER as i32 && status < UBRK_WORD_LETTER_LIMIT as i32 {
            return Tagged_String_::new_ReadOnly_InternalizedString(
                ReadOnlyRoots::new_Isolate_ptr(isolate).letter_string(),
            );
        }
        if status >= UBRK_WORD_KANA as i32 && status < UBRK_WORD_KANA_LIMIT as i32 {
            return Tagged_String_::new_ReadOnly_InternalizedString(
                ReadOnlyRoots::new_Isolate_ptr(isolate).kana_string(),
            );
        }
        if status >= UBRK_WORD_IDEO as i32 && status < UBRK_WORD_IDEO_LIMIT as i32 {
            return Tagged_String_::new_ReadOnly_InternalizedString(
                ReadOnlyRoots::new_Isolate_ptr(isolate).ideo_string(),
            );
        }
        Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).unknown_string())
    }

    pub unsafe fn GetAvailableLocales() -> *const set_string { Intl::GetAvailableLocales() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSV8BreakIterator {
    pub base: JSObject,
    pub locale_: TaggedMember_String_,
    pub icu_iterator_with_text_: TaggedMember_e0a6,
    pub bound_adopt_text_: TaggedMember_Union_Undefined_JSFunction,
    pub bound_first_: TaggedMember_Union_Undefined_JSFunction,
    pub bound_next_: TaggedMember_Union_Undefined_JSFunction,
    pub bound_current_: TaggedMember_Union_Undefined_JSFunction,
    pub bound_break_type_: TaggedMember_Union_Undefined_JSFunction,
}

impl JSV8BreakIterator {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}
