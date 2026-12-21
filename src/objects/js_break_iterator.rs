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
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_shared_with_arg, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::ubrk::{
    UBRK_WORD_IDEO, UBRK_WORD_IDEO_LIMIT, UBRK_WORD_KANA, UBRK_WORD_KANA_LIMIT, UBRK_WORD_LETTER,
    UBRK_WORD_LETTER_LIMIT, UBRK_WORD_NONE, UBRK_WORD_NONE_LIMIT, UBRK_WORD_NUMBER, UBRK_WORD_NUMBER_LIMIT,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure};
use crate::lib::vector::vector;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{IcuBreakIteratorWithText, Intl, ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::get_string_option_string_view;
use crate::src::objects::property_details::NONE;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSV8BreakIterator {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_iterator_with_text: TaggedMember<CppGCManaged<IcuBreakIteratorWithText>>,
    pub bound_adopt_text: TaggedMember<Union<Undefined, JSFunction>>,
    pub bound_first: TaggedMember<Union<Undefined, JSFunction>>,
    pub bound_next: TaggedMember<Union<Undefined, JSFunction>>,
    pub bound_current: TaggedMember<Union<Undefined, JSFunction>>,
    pub bound_break_type: TaggedMember<Union<Undefined, JSFunction>>,
}

rt::derives!(JSV8BreakIterator, base: JSObject);

impl JSV8BreakIterator {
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
    pub unsafe fn icu_iterator_with_text(&self) -> Tagged<CppGCManaged<IcuBreakIteratorWithText>> {
        cast::<CppGCManaged<IcuBreakIteratorWithText>, CppGCManaged<IcuBreakIteratorWithText>, _, _>(
            self.icu_iterator_with_text.load(),
        )
    }

    #[inline]
    pub unsafe fn set_icu_iterator_with_text(
        &self,
        value: Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
        mode: WriteBarrierMode,
    ) {
        self.icu_iterator_with_text.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_adopt_text(&self) -> TaggedUnion<Union<Undefined, JSFunction>> {
        self.bound_adopt_text.load_2()
    }

    #[inline]
    pub unsafe fn set_bound_adopt_text(
        &self,
        value: TaggedUnion<Union<Undefined, JSFunction>>,
        mode: WriteBarrierMode,
    ) {
        self.bound_adopt_text.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_first(&self) -> TaggedUnion<Union<Undefined, JSFunction>> { self.bound_first.load_2() }

    #[inline]
    pub unsafe fn set_bound_first(&self, value: TaggedUnion<Union<Undefined, JSFunction>>, mode: WriteBarrierMode) {
        self.bound_first.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_next(&self) -> TaggedUnion<Union<Undefined, JSFunction>> { self.bound_next.load_2() }

    #[inline]
    pub unsafe fn set_bound_next(&self, value: TaggedUnion<Union<Undefined, JSFunction>>, mode: WriteBarrierMode) {
        self.bound_next.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_current(&self) -> TaggedUnion<Union<Undefined, JSFunction>> { self.bound_current.load_2() }

    #[inline]
    pub unsafe fn set_bound_current(&self, value: TaggedUnion<Union<Undefined, JSFunction>>, mode: WriteBarrierMode) {
        self.bound_current.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn bound_break_type(&self) -> TaggedUnion<Union<Undefined, JSFunction>> {
        self.bound_break_type.load_2()
    }

    #[inline]
    pub unsafe fn set_bound_break_type(
        &self,
        value: TaggedUnion<Union<Undefined, JSFunction>>,
        mode: WriteBarrierMode,
    ) {
        self.bound_break_type.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::<Self>::new();
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        let mut options = <DirectHandle<JSReceiver>>::new();
        if is_undefined_object(options_obj.deref_object()) {
            options = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
        } else if !Object::to_object_object_direct_handle(isolate, options_obj, service).to(options.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Extract locale string
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let matcher = maybe_locale_matcher.from_just();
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
        // Extract type from options
        let maybe_type = get_string_option_string_view::<MakeType>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().type_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                string_view::of(c"word"),
                string_view::of(c"character"),
                string_view::of(c"sentence"),
                string_view::of(c"line"),
            ])))),
            span::from_array(Ptr::to(&mut array::<MakeType, 4> {
                __elems: [MakeType::WORD, MakeType::CHARACTER, MakeType::SENTENCE, MakeType::LINE],
            })),
            optional_2::from_value(MakeType::WORD),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_enum = maybe_type.from_just();
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        rt::dcheck!(icu_locale.is_bogus() == 0);
        // Construct break_iterator using icu_locale and type
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<BreakIterator, default_delete<BreakIterator>>, break_iterator = unique_ptr::<BreakIterator, default_delete<BreakIterator>>::from_ptrrtcvoid(Ptr::null()));
        match type_enum {
            MakeType::CHARACTER => {
                break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_character_instance(icu_locale.raw(), status.p().raw())));
            }
            MakeType::SENTENCE => {
                break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_sentence_instance(icu_locale.raw(), status.p().raw())));
            }
            MakeType::LINE => {
                isolate.count_usage(UseCounterFeature::BreakIteratorTypeLine);
                break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_line_instance(icu_locale.raw(), status.p().raw())));
            }
            _ => {
                isolate.count_usage(UseCounterFeature::BreakIteratorTypeWord);
                break_iterator
                    .reset::<(), (), (), ()>(Ptr::new(create_word_instance(icu_locale.raw(), status.p().raw())));
            }
        }
        // Error handling for break_iterator
        if u_failure(status) != 0 || eq_unique_ptr(break_iterator, Ptr::null()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        isolate.count_usage(UseCounterFeature::BreakIterator);
        // Construct the managed holder; initially the string is null
        rt::scoped!(
            shared_ptr<IcuBreakIteratorWithText>,
            iterator_with_text = make_shared_with_arg::<IcuBreakIteratorWithText, _, _>(break_iterator.p())
        );
        let managed = <DirectHandle<CppGCManaged<IcuBreakIteratorWithText>>>::from_handle(CppGCManaged::<
            IcuBreakIteratorWithText,
        >::create(
            isolate,
            0,
            shared_ptr::new_move(iterator_with_text.p()),
            AllocationType::Young,
        ));
        let locale_str = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(r.locale.c_str(), AllocationType::Young),
        );
        // Now all properties are ready, so we can allocate the result object.
        let break_iterator_holder = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        break_iterator_holder.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        break_iterator_holder.set_icu_iterator_with_text(managed.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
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
        isolate: Ptr<Isolate>,
        break_iterator: DirectHandle<Self>,
    ) -> DirectHandle<JSObject> {
        let factory = isolate.factory();
        let as_string = move |break_iterator: Ptr<BreakIterator>| -> Handle_2<InternalizedString> {
            // Since the developer calling the Intl.v8BreakIterator already know the
            // type, we usually do not need to know the type unless the
            // resolvedOptions() is called, we use the following trick to figure out the
            // type instead of storing it with the JSV8BreakIterator object to save
            // memory. This routine is not fast but should be seldom used only.

            // We need to clone a copy of break iterator because we need to setText to
            // it.
            rt::scoped!(unique_ptr<BreakIterator, default_delete<BreakIterator>>, cloned_break_iterator = unique_ptr::<BreakIterator, default_delete<BreakIterator>>::with_ptr(Ptr::new(((*break_iterator.cast::<Ptr<BreakIteratorVtable>>()).clone)(break_iterator.raw()))));
            // Use a magic string "He is." to call next().
            //  character type: will return 1 for "H"
            //  word type: will return 2 for "He"
            //  line type: will return 3 for "He "
            //  sentence type: will return 6 for "He is."
            rt::local!(data, UnicodeString);
            construct_from_str_2(data.raw(), c"He is.".as_ptr());
            let _data = rt::guard(data);
            let object = cloned_break_iterator.arrow();
            ((*object.cast::<Ptr<BreakIteratorVtable>>()).set_text)(object.raw(), data.raw());
            let object_2 = cloned_break_iterator.arrow();
            match ((*object_2.cast::<Ptr<BreakIteratorVtable>>()).next)(object_2.raw()) {
                // After "H"
                1 => isolate.factory().character_string(),
                // After "He"
                2 => isolate.factory().word_string(),
                // After "He "
                3 => isolate.factory().line_string(),
                // After "He is."
                6 => isolate.factory().sentence_string(),
                _ => unreachable!(),
            }
        };
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = <DirectHandle<String>>::with_object(break_iterator.locale(), isolate);
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.locale_string()),
            DirectHandle::from_direct_handle(locale),
            NONE,
        );
        let string = <DirectHandle<String>>::from_handle_internalized_string(as_string(
            Ptr::to(
                &mut rt::scoped(
                    break_iterator
                        .icu_iterator_with_text()
                        .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>(),
                )
                .0,
            )
            .arrow_mut()
            .iterator(),
        ));
        JSObject::add_property(
            isolate,
            result,
            DirectHandle::from_handle_internalized_string(factory.type_string()),
            DirectHandle::from_direct_handle(string),
            NONE,
        );
        result
    }

    pub unsafe fn adopt_text(isolate: Ptr<Isolate>, break_iterator: DirectHandle<Self>, text: DirectHandle<String>) {
        Ptr::to(
            &mut rt::scoped(
                break_iterator
                    .icu_iterator_with_text()
                    .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>(),
            )
            .0,
        )
        .arrow_mut()
        .set_text(isolate, text);
    }

    pub unsafe fn current(
        isolate: Ptr<Isolate>,
        break_iterator: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
        DirectHandle::from_handle_number(isolate.factory().new_number_from_int({
            *t.p().m() = break_iterator
                .icu_iterator_with_text()
                .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>();
            let object = t.live().arrow_mut().iterator();
            ((*object.cast::<Ptr<BreakIteratorVtable>>()).current)(object.raw())
        }))
    }

    pub unsafe fn first(
        isolate: Ptr<Isolate>,
        break_iterator: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
        DirectHandle::from_handle_number(isolate.factory().new_number_from_int({
            *t.p().m() = break_iterator
                .icu_iterator_with_text()
                .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>();
            let object = t.live().arrow_mut().iterator();
            ((*object.cast::<Ptr<BreakIteratorVtable>>()).first)(object.raw())
        }))
    }

    pub unsafe fn next(
        isolate: Ptr<Isolate>,
        break_iterator: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        rt::temp!(t, CppGCManagedPtr<IcuBreakIteratorWithText>);
        DirectHandle::from_handle_number(isolate.factory().new_number_from_int({
            *t.p().m() = break_iterator
                .icu_iterator_with_text()
                .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>();
            let object = t.live().arrow_mut().iterator();
            ((*object.cast::<Ptr<BreakIteratorVtable>>()).next)(object.raw())
        }))
    }

    pub unsafe fn break_type(isolate: Ptr<Isolate>, break_iterator: DirectHandle<Self>) -> Tagged<String> {
        let status: i32 = {
            rt::scoped!(
                CppGCManagedPtr<IcuBreakIteratorWithText>,
                t = break_iterator
                    .icu_iterator_with_text()
                    .ptr::<{ TypeIdForManaged::<IcuBreakIteratorWithText>::VALUE as u32 }>()
            );
            let object = t.arrow_mut().iterator();
            ((*object.cast::<Ptr<BreakIteratorVtable>>()).get_rule_status)(object.raw())
        };
        // Keep return values in sync with JavaScript break_type enum.
        if status >= UBRK_WORD_NONE as i32 && status < UBRK_WORD_NONE_LIMIT as i32 {
            return Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).none_string());
        }
        if status >= UBRK_WORD_NUMBER as i32 && status < UBRK_WORD_NUMBER_LIMIT as i32 {
            return Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).number_string_2());
        }
        if status >= UBRK_WORD_LETTER as i32 && status < UBRK_WORD_LETTER_LIMIT as i32 {
            return Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).letter_string());
        }
        if status >= UBRK_WORD_KANA as i32 && status < UBRK_WORD_KANA_LIMIT as i32 {
            return Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).kana_string());
        }
        if status >= UBRK_WORD_IDEO as i32 && status < UBRK_WORD_IDEO_LIMIT as i32 {
            return Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).ideo_string());
        }
        Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).unknown_string())
    }

    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { Intl::get_available_locales() }
}
