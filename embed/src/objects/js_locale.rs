// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-locale-inl.h, src/objects/js-locale.cc, src/objects/js-locale.h
// What libv8.so has in another form than src/objects/js_locale.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

pub unsafe fn get_keyword_values_from_locale_calendar(
    isolate: *mut Isolate,
    key: *const i8,
    unicode_key: *const i8,
    locale: *const Locale,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut status = U_ZERO_ERROR;
    let mut ext = rt::room!(string);
    Locale::get_unicode_keyword_value(
        &raw mut ext,
        locale,
        {
            rt::local!(StringPiece, v = construct_from_str(unicode_key));
            *v
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !string::empty(&raw const ext) {
        let fixed_array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let str_ = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            string::c_str_i8(&raw const ext),
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        return MaybeDirectHandle::from_handle(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(get_keyword_values_for_locale(key, locale, commonly_used as i8, &raw mut status)));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    {
        rt::temp!(t, function_5<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>);
        rt::temp!(t_2, function_3<*const i8>);
        function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::construct(
            t.p(),
            GetKeywordValuesFromLocaleClosure::<Calendar> { unicode_key, _of: PhantomData },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct(t_2.p(), removes);
                t_2.live()
            },
            sort,
        )
    }
}

pub unsafe fn get_keyword_values_from_locale_collator(
    isolate: *mut Isolate,
    key: *const i8,
    unicode_key: *const i8,
    locale: *const Locale,
    removes: Option<unsafe fn(*const i8) -> bool>,
    commonly_used: bool,
    sort: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = Isolate::factory(isolate);
    let mut status = U_ZERO_ERROR;
    let mut ext = rt::room!(string);
    Locale::get_unicode_keyword_value(
        &raw mut ext,
        locale,
        {
            rt::local!(StringPiece, v = construct_from_str(unicode_key));
            *v
        },
        &raw mut status,
    );
    let _ext = rt::guard(&raw mut ext);
    if !string::empty(&raw const ext) {
        let fixed_array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let str_ = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            string::c_str_i8(&raw const ext),
            AllocationType::Young,
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            fixed_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl(str_.deref().base.base),
            DEFAULT_MODE,
        );
        return MaybeDirectHandle::from_handle(Factory::new_js_array_with_elements(
            factory,
            DirectHandle::from_direct_handle_fixed_array(fixed_array),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
    }
    status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(get_keyword_values_for_locale_2(key, locale, commonly_used as i8, &raw mut status)));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    {
        rt::temp!(t, function_5<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>);
        rt::temp!(t_2, function_3<*const i8>);
        function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::construct(
            t.p(),
            GetKeywordValuesFromLocaleClosure::<Collator> { unicode_key, _of: PhantomData },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct(t_2.p(), removes);
                t_2.live()
            },
            sort,
        )
    }
}

impl JSLocale {
    pub unsafe fn get_time_zones(isolate: *mut Isolate, locale: DirectHandle<Self>) -> MaybeDirectHandle<Object> {
        // Let loc be the this value.

        // Perform ? RequireInternalSlot(loc, [[InitializedLocale]])

        // Let locale be loc.[[Locale]].
        rt::object!(
            Locale,
            icu_locale = construct_copy(ManagedPtr::deref(
                &mut rt::scoped(Managed::ptr::<{ ICU_LOCALE_TAG }>(
                    Self::icu_locale(locale.arrow().arrow().arrow()).arrow()
                ))
                .0
            ))
        );
        let factory = Isolate::factory(isolate);
        // If the unicode_language_id production of locale does not contain the
        // ["-" unicode_region_subtag] sequence, return undefined.
        let region = get_country(icu_locale);
        if region.is_null() || rt::strlen(region) == 0 {
            return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            ));
        }
        // Return TimeZonesOfLocale(loc).

        // Let locale be loc.[[Locale]].

        // Assert: locale matches the unicode_locale_id production.

        // Let region be the substring of locale corresponding to the
        // unicode_region_subtag production of the unicode_language_id.

        // Let list be a List of 1 or more time zone identifiers, which must be String
        // values indicating a Zone or Link name of the IANA Time Zone Database,
        // sorted in descending preference of those in common use in region.
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(create_time_zone_id_enumeration(UCAL_ZONE_TYPE_CANONICAL, region, ptr::null(), &raw mut status)));
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        MaybeDirectHandle::from_maybe_direct_handle(Intl::to_js_array(isolate, &mut rt::scoped(function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::from_mutrtcvoid(ptr::null_mut())).0, enumeration.get(), &mut rt::scoped(<function_3<*const i8>>::from_mutrtcvoid(ptr::null_mut())).0, true))
    }
}
