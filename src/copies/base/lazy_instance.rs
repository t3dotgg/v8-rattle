// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::include::v8_platform::PageAllocator;
use crate::lib::functional::LessStringView;
use crate::lib::initializer_list::InitializerListStringView;
use crate::lib::memory::UniquePtrSourcePositionTable;
use crate::lib::set::SetStringView;
use crate::lib::vector::VectorHeapBase;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl, LazyInstanceImplCalendarCache, LazyInstanceImplCheckCalendar,
    LazyInstanceImplCheckCalendar_2, LazyInstanceImplCheckListPattern, LazyInstanceImplCheckNumberElements,
    LazyInstanceImplCollatorAvailableLocales, LazyInstanceImplDateFormatCache,
    LazyInstanceImplDateTimePatternGeneratorCache, LazyInstanceImplHeapBase, LazyInstanceImplICStats,
    LazyInstanceImplPatternItems, LazyInstanceImplPluralRulesAvailableLocales, LazyInstanceImplRecursiveMutex,
    LazyInstanceImplResourceAvailableCurrencies, LazyInstanceImplSkipResourceCheck, LazyInstanceImplSpecialTimeZoneMap,
    LazyInstanceImplUnitFactory, LeakyObject, StaticallyAllocatedInstanceTrait, ThreadSafeInitOnceTrait,
};
use crate::src::base::platform::mutex::RecursiveMutex;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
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

impl StaticallyAllocatedInstanceTrait<VectorHeapBase> {
    #[inline]
    pub unsafe fn init_storage_using_trait_heap_base(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<VectorHeapBase>::construct_heap_base(storage as *mut rt::c_void);
    }
}

impl DefaultConstructTrait<VectorHeapBase> {
    /// Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn construct_heap_base(allocated_ptr: *mut rt::c_void) {
        rt::new_at(allocated_ptr as *mut VectorHeapBase, VectorHeapBase::new());
    }
}

impl LazyInstanceImplHeapBase {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<VectorHeapBase>::init_storage_using_trait_heap_base(
            storage as *mut [i8; 24],
        );
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplRecursiveMutex {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<RecursiveMutex>::init_storage_using_trait_default_construct_trait::<16>(
            storage as *mut [i8; 16],
        );
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplResourceAvailableCurrencies {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<ResourceAvailableCurrencies>::init_storage_using_trait::<
            24,
            DefaultConstructTrait<ResourceAvailableCurrencies>,
        >(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCalendarCache {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CalendarCache>::init_storage_using_trait_default_construct_trait::<312>(
            storage as *mut [i8; 312],
        );
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCollatorAvailableLocales {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CollatorAvailableLocales>::init_storage_using_trait::<
            32,
            DefaultConstructTrait<CollatorAvailableLocales>,
        >(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplDateFormatCache {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<DateFormatCache>::init_storage_using_trait_default_construct_trait::<312>(
            storage as *mut [i8; 312],
        );
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplDateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<DateTimePatternGeneratorCache>::init_storage_using_trait_default_construct_trait::<312>(storage as *mut [i8; 312]);
    }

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
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<32, H11Trait>(storage as *mut [i8; 32]);
    }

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
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<32, H12Trait>(storage as *mut [i8; 32]);
    }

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
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<32, H23Trait>(storage as *mut [i8; 32]);
    }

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
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<32, H24Trait>(storage as *mut [i8; 32]);
    }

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
        StaticallyAllocatedInstanceTrait::<Pattern>::init_storage_using_trait::<32, HDefaultTrait>(
            storage as *mut [i8; 32],
        );
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplPatternItems {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<PatternItems>::init_storage_using_trait::<
            32,
            DefaultConstructTrait<PatternItems>,
        >(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplPluralRulesAvailableLocales {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<PluralRulesAvailableLocales>::init_storage_using_trait::<
            24,
            DefaultConstructTrait<PluralRulesAvailableLocales>,
        >(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplSpecialTimeZoneMap {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<SpecialTimeZoneMap>::init_storage_using_trait::<
            24,
            DefaultConstructTrait<SpecialTimeZoneMap>,
        >(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplUnitFactory {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<UnitFactory>::init_storage_using_trait::<
            32,
            DefaultConstructTrait<UnitFactory>,
        >(storage as *mut [i8; 32]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplICStats {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<ICStats>::init_storage_using_trait::<128, DefaultConstructTrait<ICStats>>(
            storage as *mut [i8; 128],
        );
    }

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
            24,
            DefaultConstructTrait<AvailableLocales<CheckCalendar>>,
        >(storage as *mut [i8; 24]);
    }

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
            24,
            DefaultConstructTrait<AvailableLocales<intl_objects::CheckCalendar>>,
        >(storage as *mut [i8; 24]);
    }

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
            24,
            DefaultConstructTrait<AvailableLocales<CheckListPattern>>,
        >(storage as *mut [i8; 24]);
    }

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
            24,
            DefaultConstructTrait<AvailableLocales<CheckNumberElements>>,
        >(storage as *mut [i8; 24]);
    }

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
            24,
            DefaultConstructTrait<AvailableLocales<SkipResourceCheck>>,
        >(storage as *mut [i8; 24]);
    }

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
    pub unsafe fn construct_from_string_view(this: *mut Self, args: InitializerListStringView) {
        SetStringView::construct_with_il_2(
            &raw mut (*this).storage as *mut SetStringView,
            args,
            rt::zeroed!(LessStringView),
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
                UniquePtrSourcePositionTable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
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
