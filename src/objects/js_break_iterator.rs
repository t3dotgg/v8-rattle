// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-break-iterator-inl.h, src/objects/js-break-iterator.cc, src/objects/js-break-iterator.h

use crate::imports::{
    construct_copy, construct_from_str_2, create_character_instance, create_line_instance, create_sentence_instance,
    create_word_instance,
};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE};
use crate::lib::array::{array, to_array_4};
use crate::lib::memory::{UniquePtrBreakIterator, default_delete, eq_unique_ptr, make_shared, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NONE, UBRK_WORD_NONE_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure};
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl, MatcherOption, ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::get_string_option_string_view_make_type;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUndefinedUnionJSFunction};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberUndefinedJSFunction};
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSV8BreakIterator {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_iterator_with_text: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub bound_adopt_text: TaggedMemberUndefinedJSFunction,
    pub bound_first: TaggedMemberUndefinedJSFunction,
    pub bound_next: TaggedMemberUndefinedJSFunction,
    pub bound_current: TaggedMemberUndefinedJSFunction,
    pub bound_break_type: TaggedMemberUndefinedJSFunction,
}

impl JSV8BreakIterator {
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
    pub unsafe fn icu_iterator_with_text(this: *const Self) -> Tagged<CppGCManaged<IcuBreakIteratorWithText>> {
        cast::<
            Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
            Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
            CppGCManaged<IcuBreakIteratorWithText>,
            CppGCManaged<IcuBreakIteratorWithText>,
        >((*this).icu_iterator_with_text.load())
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(
        this: *mut Self,
        value: Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>>::store(
            &raw mut (*this).icu_iterator_with_text,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_adopt_text(this: *const Self) -> TaggedUndefinedUnionJSFunction {
        (*this).bound_adopt_text.load_2()
    }

    #[inline]
    pub unsafe fn set_bound_adopt_text(this: *mut Self, value: TaggedUndefinedUnionJSFunction, mode: WriteBarrierMode) {
        TaggedMemberUndefinedJSFunction::store_heap_object_ptr(
            &raw mut (*this).bound_adopt_text,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_first(this: *const Self) -> TaggedUndefinedUnionJSFunction { (*this).bound_first.load_2() }

    #[inline]
    pub unsafe fn set_bound_first(this: *mut Self, value: TaggedUndefinedUnionJSFunction, mode: WriteBarrierMode) {
        TaggedMemberUndefinedJSFunction::store_heap_object_ptr(
            &raw mut (*this).bound_first,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_next(this: *const Self) -> TaggedUndefinedUnionJSFunction { (*this).bound_next.load_2() }

    #[inline]
    pub unsafe fn set_bound_next(this: *mut Self, value: TaggedUndefinedUnionJSFunction, mode: WriteBarrierMode) {
        TaggedMemberUndefinedJSFunction::store_heap_object_ptr(
            &raw mut (*this).bound_next,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_current(this: *const Self) -> TaggedUndefinedUnionJSFunction { (*this).bound_current.load_2() }

    #[inline]
    pub unsafe fn set_bound_current(this: *mut Self, value: TaggedUndefinedUnionJSFunction, mode: WriteBarrierMode) {
        TaggedMemberUndefinedJSFunction::store_heap_object_ptr(
            &raw mut (*this).bound_current,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn bound_break_type(this: *const Self) -> TaggedUndefinedUnionJSFunction {
        (*this).bound_break_type.load_2()
    }

    #[inline]
    pub unsafe fn set_bound_break_type(this: *mut Self, value: TaggedUndefinedUnionJSFunction, mode: WriteBarrierMode) {
        TaggedMemberUndefinedJSFunction::store_heap_object_ptr(
            &raw mut (*this).bound_break_type,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new();
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        let mut options = DirectHandle::<JSReceiver>::new();
        if is_undefined_object(options_obj.deref_object()) {
            options =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
        } else if !Object::to_object_object_direct_handle(isolate, options_obj, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Extract locale string
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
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
        // Extract type from options
        let maybe_type = get_string_option_string_view_make_type(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
                *const [basic_string_view<i8, CharTraitsI8>; 4],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"word".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"character".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sentence".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"line".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<MakeType, *const MakeType>::from_array_arr::<4>(&array::<MakeType, 4> {
                __elems: [MakeType::WORD, MakeType::CHARACTER, MakeType::SENTENCE, MakeType::LINE],
            }),
            optional::<MakeType>::from_v(MakeType::WORD),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_enum = Maybe::<MakeType>::from_just(&raw const maybe_type);
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        // Construct break_iterator using icu_locale and type
        let mut status = U_ZERO_ERROR;
        rt::scoped!(
            UniquePtrBreakIterator,
            break_iterator = UniquePtrBreakIterator::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        );
        match type_enum {
            MakeType::CHARACTER => {
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut break_iterator,
                    create_character_instance(icu_locale, &raw mut status),
                );
            }
            MakeType::SENTENCE => {
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut break_iterator,
                    create_sentence_instance(icu_locale, &raw mut status),
                );
            }
            MakeType::LINE => {
                Isolate::count_usage(isolate, UseCounterFeature::BreakIteratorTypeLine);
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut break_iterator,
                    create_line_instance(icu_locale, &raw mut status),
                );
            }
            _ => {
                Isolate::count_usage(isolate, UseCounterFeature::BreakIteratorTypeWord);
                UniquePtrBreakIterator::reset_break_iterator(
                    &raw mut break_iterator,
                    create_word_instance(icu_locale, &raw mut status),
                );
            }
        }
        // Error handling for break_iterator
        if u_failure(status) != 0
            || eq_unique_ptr::<BreakIterator, default_delete<BreakIterator>>(
                break_iterator,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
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
        Isolate::count_usage(isolate, UseCounterFeature::BreakIterator);
        // Construct the managed holder; initially the string is null
        rt::scoped!(
            shared_ptr<IcuBreakIteratorWithText>,
            iterator_with_text =
                make_shared::<*mut UniquePtrBreakIterator, IcuBreakIteratorWithText, UniquePtrBreakIterator>(
                    &raw mut break_iterator
                )
        );
        let managed = DirectHandle::<CppGCManaged<IcuBreakIteratorWithText>>::from_handle(CppGCManaged::<
            IcuBreakIteratorWithText,
        >::create(
            isolate,
            0,
            <shared_ptr<IcuBreakIteratorWithText>>::new_move(&raw mut iterator_with_text),
            AllocationType::Young,
        ));
        let locale_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const (*r).locale),
            AllocationType::Young,
        ));
        // Now all properties are ready, so we can allocate the result object.
        let break_iterator_holder =
            DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
                Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
            ));
        Self::set_locale(
            break_iterator_holder.arrow().arrow().arrow(),
            locale_str.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_icu_iterator_with_text(
            break_iterator_holder.arrow().arrow().arrow(),
            managed.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(break_iterator_holder)
    }
}

/// Extract type from options
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MakeType {
    CHARACTER,
    WORD,
    SENTENCE,
    LINE,
}

impl JSV8BreakIterator {
    pub unsafe fn resolved_options(
        isolate: *mut Isolate,
        break_iterator: DirectHandle<Self>,
    ) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        let as_string = ResolvedOptionsClosure { isolate };
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = DirectHandle::<String>::with_object(Self::locale(break_iterator.arrow().arrow().arrow()), isolate);
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::locale_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(locale),
            NONE,
        );
        let string = DirectHandle::<String>::from_handle_internalized_string(ResolvedOptionsClosure::call(
            &raw const as_string,
            IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(
                &mut rt::scoped(CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
                >(
                    Self::icu_iterator_with_text(break_iterator.arrow().arrow().arrow()).arrow()
                ))
                .0,
            )),
        ));
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(string),
            NONE,
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedOptionsClosure {
    pub isolate: *mut Isolate,
}

impl ResolvedOptionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, break_iterator: *mut BreakIterator) -> Handle<InternalizedString> {
        // Since the developer calling the Intl.v8BreakIterator already know the
        // type, we usually do not need to know the type unless the
        // resolvedOptions() is called, we use the following trick to figure out the
        // type instead of storing it with the JSV8BreakIterator object to save
        // memory. This routine is not fast but should be seldom used only.

        // We need to clone a copy of break iterator because we need to setText to
        // it.
        rt::scoped!(
            UniquePtrBreakIterator,
            cloned_break_iterator = UniquePtrBreakIterator::with_p(((**(break_iterator
                as *const *const BreakIteratorVtable))
                .clone)(break_iterator))
        );
        // Use a magic string "He is." to call next().
        //  character type: will return 1 for "H"
        //  word type: will return 2 for "He"
        //  line type: will return 3 for "He "
        //  sentence type: will return 6 for "He is."
        rt::object!(UnicodeString, data = construct_from_str_2(c"He is.".as_ptr()));
        let object = cloned_break_iterator.arrow();
        ((**(object as *const *const BreakIteratorVtable)).set_text)(object, data);
        let object_2 = cloned_break_iterator.arrow();
        match ((**(object_2 as *const *const BreakIteratorVtable)).next)(object_2) {
            // After "H"
            1 => FactoryBase::<Factory>::character_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            // After "He"
            2 => FactoryBase::<Factory>::word_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            // After "He "
            3 => FactoryBase::<Factory>::line_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            // After "He is."
            6 => FactoryBase::<Factory>::sentence_string::<Isolate>(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
            _ => unreachable!(),
        }
    }
}

impl JSV8BreakIterator {
    pub unsafe fn adopt_text(isolate: *mut Isolate, break_iterator: DirectHandle<Self>, text: DirectHandle<String>) {
        IcuBreakIteratorWithText::set_text(
            CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(
                &mut rt::scoped(CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
                >(
                    Self::icu_iterator_with_text(break_iterator.arrow().arrow().arrow()).arrow()
                ))
                .0,
            ),
            isolate,
            text,
        );
    }

    pub unsafe fn current(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<Object> {
        rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            {
                *t.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
                >(Self::icu_iterator_with_text(break_iterator.arrow().arrow().arrow()).arrow());
                let object =
                    IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(t.live()))
                        as *const BreakIterator;
                ((**(object as *const *const BreakIteratorVtable)).current)(object)
            },
        ))
    }

    pub unsafe fn first(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<Object> {
        rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            {
                *t.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
                >(Self::icu_iterator_with_text(break_iterator.arrow().arrow().arrow()).arrow());
                let object =
                    IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(t.live()));
                ((**(object as *const *const BreakIteratorVtable)).first)(object)
            },
        ))
    }

    pub unsafe fn next(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> DirectHandle<Object> {
        rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
        DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_from_int(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            {
                *t.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                    { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
                >(Self::icu_iterator_with_text(break_iterator.arrow().arrow().arrow()).arrow());
                let object =
                    IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(t.live()));
                ((**(object as *const *const BreakIteratorVtable)).next)(object)
            },
        ))
    }

    pub unsafe fn break_type(isolate: *mut Isolate, break_iterator: DirectHandle<Self>) -> Tagged<String> {
        let status: i32 = {
            rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
            *t.p() = CppGCManaged::<IcuBreakIteratorWithText>::ptr::<
                { TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 },
            >(Self::icu_iterator_with_text(break_iterator.arrow().arrow().arrow()).arrow());
            let object =
                IcuBreakIteratorWithText::iterator(CppGCManagedPtr::<IcuBreakIteratorWithText>::arrow(t.live()))
                    as *const BreakIterator;
            ((**(object as *const *const BreakIteratorVtable)).get_rule_status)(object)
        };
        // Keep return values in sync with JavaScript break_type enum.
        if status >= UBRK_WORD_NONE as i32 && status < UBRK_WORD_NONE_LIMIT as i32 {
            return <Tagged<String>>::from_tagged_internalized_string(
                ReadOnlyRoots::from_isolate(isolate).none_string(),
            );
        }
        if status >= UBRK_WORD_NUMBER as i32 && status < UBRK_WORD_NUMBER_LIMIT as i32 {
            return <Tagged<String>>::from_tagged_internalized_string(
                ReadOnlyRoots::from_isolate(isolate).number_string_2(),
            );
        }
        if status >= UBRK_WORD_LETTER as i32 && status < UBRK_WORD_LETTER_LIMIT as i32 {
            return <Tagged<String>>::from_tagged_internalized_string(
                ReadOnlyRoots::from_isolate(isolate).letter_string(),
            );
        }
        if status >= UBRK_WORD_KANA as i32 && status < UBRK_WORD_KANA_LIMIT as i32 {
            return <Tagged<String>>::from_tagged_internalized_string(
                ReadOnlyRoots::from_isolate(isolate).kana_string(),
            );
        }
        if status >= UBRK_WORD_IDEO as i32 && status < UBRK_WORD_IDEO_LIMIT as i32 {
            return <Tagged<String>>::from_tagged_internalized_string(
                ReadOnlyRoots::from_isolate(isolate).ideo_string(),
            );
        }
        <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).unknown_string())
    }

    pub unsafe fn get_available_locales() -> *const SetStringString { Intl::get_available_locales() }
}
