// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use std::ptr;
use crate::include::v8_platform::PageAllocator;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, unique_ptr};
use crate::lib::set::SetStringView;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl, LazyInstanceImplCheckCalendar, LazyInstanceImplCheckCalendar_2,
    LazyInstanceImplCheckListPattern, LazyInstanceImplCheckNumberElements, LazyInstanceImplHeapBase,
    LazyInstanceImplSkipResourceCheck, LazyRecursiveMutex, LeakyObject, StaticallyAllocatedInstanceTrait,
    ThreadSafeInitOnceTrait,
};
use crate::src::base::platform::mutex::RecursiveMutex;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::ic::ic_stats::ICStats;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::intl_objects;
use crate::src::objects::intl_objects::{AvailableLocales, ResourceAvailableCurrencies, SkipResourceCheck};
use crate::src::objects::js_collator::CollatorAvailableLocales;
use crate::src::objects::js_date_time_format::{
    CalendarCache, DateFormatCache, DateTimePatternGeneratorCache, H11Trait, H12Trait, H23Trait, H24Trait,
    HDefaultTrait, Pattern, PatternItems, SpecialTimeZoneMap,
};
use crate::src::objects::js_display_names::CheckCalendar;
use crate::src::objects::js_list_format::CheckListPattern;
use crate::src::objects::js_number_format::{CheckNumberElements, UnitFactory};
use crate::src::objects::js_plural_rules::PluralRulesAvailableLocales;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryCodeType, LineAndColumn};

impl LazyInstanceImplHeapBase {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<vector<*mut HeapBase, allocator<*mut HeapBase>>>::init_storage_using_trait_default_construct_trait_2(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyRecursiveMutex {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<RecursiveMutex>::init_storage_using_trait_default_construct_trait(
            storage as *mut [i8; 16],
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<ResourceAvailableCurrencies>::init_storage_using_trait_default_construct_trait_2(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CalendarCache>::init_storage_using_trait_default_construct_trait(
            storage as *mut [i8; 312],
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CollatorAvailableLocales>::init_storage_using_trait::<
            DefaultConstructTrait<CollatorAvailableLocales>,
            _,
        >(storage as *mut [i8; 32]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<DateFormatCache>::init_storage_using_trait_default_construct_trait(
            storage as *mut [i8; 312],
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<DateTimePatternGeneratorCache>::init_storage_using_trait_default_construct_trait(storage as *mut [i8; 312]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H11Trait> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<H11Trait, _>(storage as *mut [i8; 32]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H12Trait> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<H12Trait, _>(storage as *mut [i8; 32]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H23Trait> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<H23Trait, _>(storage as *mut [i8; 32]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H24Trait> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<H24Trait, _>(storage as *mut [i8; 32]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, HDefaultTrait> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<HDefaultTrait, _>(
            storage as *mut [i8; 32],
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<PatternItems>::init_storage_using_trait_default_construct_trait_2(
            storage as *mut [i8; 32],
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<PluralRulesAvailableLocales>::init_storage_using_trait::<
            DefaultConstructTrait<PluralRulesAvailableLocales>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<SpecialTimeZoneMap>::init_storage_using_trait::<
            DefaultConstructTrait<SpecialTimeZoneMap>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<UnitFactory>::init_storage_using_trait::<
            DefaultConstructTrait<UnitFactory>,
            _,
        >(storage as *mut [i8; 32]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<ICStats>::init_storage_using_trait::<DefaultConstructTrait<ICStats>, _>(
            storage as *mut [i8; 128],
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckCalendar_2 {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<AvailableLocales<CheckCalendar>>::init_storage_using_trait::<
            DefaultConstructTrait<AvailableLocales<CheckCalendar>>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckCalendar {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<AvailableLocales<intl_objects::CheckCalendar>>::init_storage_using_trait::<
            DefaultConstructTrait<AvailableLocales<intl_objects::CheckCalendar>>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckListPattern {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<AvailableLocales<CheckListPattern>>::init_storage_using_trait::<
            DefaultConstructTrait<AvailableLocales<CheckListPattern>>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckNumberElements {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<AvailableLocales<CheckNumberElements>>::init_storage_using_trait::<
            DefaultConstructTrait<AvailableLocales<CheckNumberElements>>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplSkipResourceCheck {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<AvailableLocales<SkipResourceCheck>>::init_storage_using_trait::<
            DefaultConstructTrait<AvailableLocales<SkipResourceCheck>>,
            _,
        >(storage as *mut [i8; 24]);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LeakyObject<CagedHeap> {
    #[inline]
    pub unsafe fn construct_page_allocator(this: *mut Self, args: *mut PageAllocator, args_2: usize) {
        CagedHeap::construct(&raw mut (*this).storage as *mut CagedHeap, args, args_2);
    }
}

impl LeakyObject<SetStringView> {
    #[inline]
    pub unsafe fn construct_from_string_view(this: *mut Self, args: initializer_list<string_view>) {
        SetStringView::construct_with_il_2(
            &raw mut (*this).storage as *mut SetStringView,
            args,
            rt::zeroed!(less<string_view>),
        );
    }
}

impl LeakyObject<CodeEntry> {
    #[inline]
    pub unsafe fn construct_code_tag(
        this: *mut Self,
        args: CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut *mut rt::c_void,
        args_6: *mut bool,
        args_7: *mut CodeEntryCodeType,
    ) {
        rt::new_at(
            &raw mut (*this).storage as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::from_mutrtcvoid(ptr::null_mut()),
                *args_6,
                *args_7,
            ),
        );
    }
}

impl LeakyObject<TypeCache> {
    #[inline]
    pub unsafe fn get_type_cache(this: *mut Self) -> *const TypeCache { &raw mut (*this).storage as *const TypeCache }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/base/lazy_instance.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
