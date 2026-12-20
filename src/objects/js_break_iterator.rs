// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-break-iterator-inl.h, src/objects/js-break-iterator.cc, src/objects/js-break-iterator.h

use crate::imports::{
    createCharacterInstance, createLineInstance, createSentenceInstance, createWordInstance,
    icu_78_ctor_Locale_ref_4c688, icu_78_ctor_i8_ptr_e511e,
};
use crate::include::v8_maybe::{Maybe, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_BreakIterator};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIterator_vtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NONE, UBRK_WORD_NONE_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_ZERO_ERROR};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_74c5;
use crate::src::copies::lib::array::to_array_const_string_view_4;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl, Intl_ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::option_utils::GetStringOption_span_const_string_view;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    Tagged_99ae, Tagged_HeapObject, Tagged_Object, Tagged_Union_Undefined_JSFunction, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedMember_String_, TaggedMember_Union_Undefined_JSFunction, TaggedMember_e0a6};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;

impl JSV8BreakIterator {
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
    pub unsafe fn icu_iterator_with_text(this: *const Self) -> Tagged_99ae {
        internal_Cast_T_SourceLocation_520_d1ea1::<
            CppGCManaged<IcuBreakIteratorWithText>,
            CppGCManaged<IcuBreakIteratorWithText>,
        >((*this).icu_iterator_with_text_.internal_load_const_2c95f(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(this: *mut Self, value: Tagged_99ae, mode: WriteBarrierMode) {
        TaggedMember_e0a6::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).icu_iterator_with_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_adopt_text(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_adopt_text_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_adopt_text(
        this: *mut Self,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_adopt_text_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_first(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_first_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_first(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_first_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_next(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_next_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_next(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_next_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_current(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_current_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_current(this: *mut Self, value: Tagged_Union_Undefined_JSFunction, mode: WriteBarrierMode) {
        TaggedMember_Union_Undefined_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_current_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_break_type(this: *const Self) -> Tagged_Union_Undefined_JSFunction {
        (*this).bound_break_type_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_bound_break_type(
        this: *mut Self,
        value: Tagged_Union_Undefined_JSFunction,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_JSFunction::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).bound_break_type_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new();
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle::<JSReceiver>::new();
        if IsUndefined(options_obj.internal_op_deref_const_1a7e3()) {
            options = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>(
                Factory::NewJSObjectWithNullProto(factory),
            );
        } else if !Object::ToObject_Object_DirectHandle(isolate, options_obj, service)
            .internal_To_T_const_289_0bbc7(&raw mut options)
        {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Extract locale string
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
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
        // Extract type from options
        let maybe_type = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<4>(&to_array_const_string_view_4(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"word".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"character".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"sentence".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"line".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<4>(&__Cr_array_b7f31::<i32, 4> {
                __elems_: [
                    jsv8_break_iterator_new_type::WORD,
                    jsv8_break_iterator_new_type::CHARACTER,
                    jsv8_break_iterator_new_type::SENTENCE,
                    jsv8_break_iterator_new_type::LINE,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(jsv8_break_iterator_new_type::WORD),
        );
        if maybe_type.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let type_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_type);
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        // Construct break_iterator using icu_locale and type
        let mut status = U_ZERO_ERROR;
        let mut break_iterator = unique_ptr_BreakIterator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        let _break_iterator = rt::guard(&raw mut break_iterator);
        match type_enum {
            jsv8_break_iterator_new_type::CHARACTER => {
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut break_iterator,
                    createCharacterInstance(icu_locale, &raw mut status),
                );
            }
            jsv8_break_iterator_new_type::SENTENCE => {
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut break_iterator,
                    createSentenceInstance(icu_locale, &raw mut status),
                );
            }
            jsv8_break_iterator_new_type::LINE => {
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBreakIteratorTypeLine);
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut break_iterator,
                    createLineInstance(icu_locale, &raw mut status),
                );
            }
            _ => {
                Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBreakIteratorTypeWord);
                unique_ptr_BreakIterator::reset_BreakIterator_ptr(
                    &raw mut break_iterator,
                    createWordInstance(icu_locale, &raw mut status),
                );
            }
        }
        // Error handling for break_iterator
        if U_FAILURE(status) != 0
            || op_eq::<BreakIterator, __Cr_default_delete_b7b17<BreakIterator>>(
                break_iterator,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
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
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kBreakIterator);
        // Construct the managed holder; initially the string is null
        let mut iterator_with_text = make_shared_74c5(&raw mut break_iterator);
        let _iterator_with_text = rt::guard(&raw mut iterator_with_text);
        let managed = DirectHandle::<CppGCManaged<IcuBreakIteratorWithText>>::internal_new_T_674_f08ef(
            CppGCManaged::<IcuBreakIteratorWithText>::Create_shared_ptr_IcuBreakIteratorWithText(
                isolate,
                0,
                shared_ptr::<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>::__Cr_new_T_8c1f9(
                    &raw mut iterator_with_text,
                ),
                allocation_type::kYoung,
            ),
        );
        let locale_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(&raw const (*r).locale),
                allocation_type::kYoung,
            ),
        );
        // Now all properties are ready, so we can allocate the result object.
        let break_iterator_holder =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(Isolate::factory(isolate), map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_locale(
            break_iterator_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            locale_str.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_iterator_with_text(
            break_iterator_holder.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(break_iterator_holder)
    }
}

/// Extract type from options
pub type JSV8BreakIterator_New_Type = i32;
pub mod jsv8_break_iterator_new_type {
    pub const CHARACTER: i32 = 0;
    pub const WORD: i32 = 1;
    pub const SENTENCE: i32 = 2;
    pub const LINE: i32 = 3;
}

impl JSV8BreakIterator {
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let as_string = JSV8BreakIterator_ResolvedOptions_Lambda { isolate };
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            Self::locale(break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(locale),
            NONE,
        );
        let string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            JSV8BreakIterator_ResolvedOptions_Lambda::call(
                &raw const as_string,
                IcuBreakIteratorWithText::iterator(CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(
                    &mut rt::scoped(CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                        { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
                    >(
                        Self::icu_iterator_with_text(
                            break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .op_arrow(),
                    ))
                    .0,
                )),
            ),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            result,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(string),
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
    pub unsafe fn call(this: *const Self, break_iterator: *mut BreakIterator) -> Handle<InternalizedString> {
        // Since the developer calling the Intl.v8BreakIterator already know the
        // type, we usually do not need to know the type unless the
        // resolvedOptions() is called, we use the following trick to figure out the
        // type instead of storing it with the JSV8BreakIterator object to save
        // memory. This routine is not fast but should be seldom used only.

        // We need to clone a copy of break iterator because we need to setText to
        // it.
        let mut cloned_break_iterator = unique_ptr_BreakIterator::new_165(((**(break_iterator
            as *const *const BreakIterator_vtable))
            .clone)(break_iterator));
        let _cloned_break_iterator = rt::guard(&raw mut cloned_break_iterator);
        // Use a magic string "He is." to call next().
        //  character type: will return 1 for "H"
        //  word type: will return 2 for "He"
        //  line type: will return 3 for "He "
        //  sentence type: will return 6 for "He is."
        rt::local!(data, UnicodeString);
        icu_78_ctor_i8_ptr_e511e(data, c"He is.".as_ptr());
        let _data = rt::guard(data);
        let this_1 = cloned_break_iterator.op_arrow();
        ((**(this_1 as *const *const BreakIterator_vtable)).setText)(this_1, data);
        let this_2 = cloned_break_iterator.op_arrow();
        match ((**(this_2 as *const *const BreakIterator_vtable)).next)(this_2) {
            // After "H"
            1 => FactoryBase::<Factory>::internal_character_string_54e8f(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            // After "He"
            2 => FactoryBase::<Factory>::internal_word_string_1e275(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            // After "He "
            3 => FactoryBase::<Factory>::internal_line_string_952cb(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            // After "He is."
            6 => FactoryBase::<Factory>::internal_sentence_string_8b8f2(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl JSV8BreakIterator {
    pub unsafe fn AdoptText(isolate: *mut Isolate, break_iterator: DirectHandle<Self>, text: DirectHandle<String_>) {
        IcuBreakIteratorWithText::SetText(
            CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(
                &mut rt::scoped(CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
                >(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                ))
                .0,
            ),
            isolate,
            text,
        );
    }

    pub unsafe fn Current(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<Object> {
        rt::temp!(t_2, CppGCManaged_Ptr<IcuBreakIteratorWithText>);
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, {
                *t_2.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
                >(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                );
                let this_1 = IcuBreakIteratorWithText::iterator(CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(
                    t_2.live(),
                )) as *const BreakIterator;
                ((**(this_1 as *const *const BreakIterator_vtable)).current)(this_1)
            }),
        )
    }

    pub unsafe fn First(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<Object> {
        rt::temp!(t_2, CppGCManaged_Ptr<IcuBreakIteratorWithText>);
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, {
                *t_2.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
                >(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                );
                let this_1 = IcuBreakIteratorWithText::iterator(
                    CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(t_2.live()),
                );
                ((**(this_1 as *const *const BreakIterator_vtable)).first)(this_1)
            }),
        )
    }

    pub unsafe fn Next(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<Object> {
        rt::temp!(t_2, CppGCManaged_Ptr<IcuBreakIteratorWithText>);
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, {
                *t_2.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
                >(
                    Self::icu_iterator_with_text(break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                );
                let this_1 = IcuBreakIteratorWithText::iterator(
                    CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(t_2.live()),
                );
                ((**(this_1 as *const *const BreakIterator_vtable)).next)(this_1)
            }),
        )
    }

    pub unsafe fn BreakType(
        isolate: *mut Isolate,
        break_iterator: DirectHandle<Self>,
    ) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let status: i32 = {
            rt::temp!(t_2, CppGCManaged_Ptr<IcuBreakIteratorWithText>);
            *t_2.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                { TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327 },
            >(
                Self::icu_iterator_with_text(break_iterator.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            );
            let this_1 =
                IcuBreakIteratorWithText::iterator(CppGCManaged_Ptr::<IcuBreakIteratorWithText>::op_arrow(t_2.live()))
                    as *const BreakIterator;
            ((**(this_1 as *const *const BreakIterator_vtable)).getRuleStatus)(this_1)
        };
        // Keep return values in sync with JavaScript BreakType enum.
        if status >= UBRK_WORD_NONE as i32 && status < UBRK_WORD_NONE_LIMIT as i32 {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).none_string(),
            );
        }
        if status >= UBRK_WORD_NUMBER as i32 && status < UBRK_WORD_NUMBER_LIMIT as i32 {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).number_string(),
            );
        }
        if status >= UBRK_WORD_LETTER as i32 && status < UBRK_WORD_LETTER_LIMIT as i32 {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).letter_string(),
            );
        }
        if status >= UBRK_WORD_KANA as i32 && status < UBRK_WORD_KANA_LIMIT as i32 {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).kana_string(),
            );
        }
        if status >= UBRK_WORD_IDEO as i32 && status < UBRK_WORD_IDEO_LIMIT as i32 {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).ideo_string(),
            );
        }
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).unknown_string(),
        )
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
