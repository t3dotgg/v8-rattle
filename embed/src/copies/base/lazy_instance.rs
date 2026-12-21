// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h
// What libv8.so has in another form than src/copies/base/lazy_instance.rs, or alone.

use super::*;
use crate::src::heap::cppgc_internal::gc_info_table::GCInfoTable;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;

impl LazyInstanceImplHeapBase {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyRecursiveMutex {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<16>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<312>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<312>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<312>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<Pattern, H11Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<Pattern, H12Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<Pattern, H23Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<Pattern, H24Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<Pattern, HDefaultTrait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<128>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImplCheckCalendar {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImplCheckCalendar_2 {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImplCheckListPattern {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImplCheckNumberElements {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

impl LazyInstanceImplSkipResourceCheck {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}

/// LeakyObject<T> wraps an object of type T, which is initialized in the
/// constructor but never destructed. Thus LeakyObject<T> is trivially
/// destructible and can be used in static (lazily initialized) variables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeakyObjectGCInfoTable {
    pub storage: rt::Room<GCInfoTable>,
}

impl LeakyObjectGCInfoTable {
    #[inline]
    pub unsafe fn construct(&self, args: Ptr<PageAllocator>, args_2: Ptr<FatalOutOfMemoryHandler>) {
        self.storage.p().cast::<GCInfoTable>().construct(args, args_2);
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<GCInfoTable> { self.storage.p().cast() }
}
