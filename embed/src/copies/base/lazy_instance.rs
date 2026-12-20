// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h
// What libv8.so has in another form than src/copies/base/lazy_instance.rs, or alone.

use super::*;
use crate::include::v8_maybe::New;
use crate::src::base::lazy_instance::{ConstructWithAllocatedPtr, ConstructWithPlatformAllocator, Construct_2};

impl<T: Copy, CreateTrait: Copy> LazyInstanceImpl<T, CreateTrait> {
    #[inline]
    pub unsafe fn init_instance<const N: usize>(storage: *mut rt::c_void)
    where
        CreateTrait: ConstructWithAllocatedPtr,
    {
        StaticallyAllocatedInstanceTrait::<T>::init_storage_using_trait::<N, CreateTrait>(storage as *mut [i8; N]);
    }
}

impl<T: Copy> LazyInstanceImpl<T, DefaultConstructTrait<T>> {
    #[inline]
    pub unsafe fn init_instance_3<const N: usize>(storage: *mut rt::c_void)
    where
        T: New,
    {
        StaticallyAllocatedInstanceTrait::<T>::init_storage_using_trait_default_construct_trait_2::<N>(
            storage as *mut [i8; N],
        );
    }

    #[inline]
    pub unsafe fn init_instance_2<const N: usize>(storage: *mut rt::c_void)
    where
        T: Construct_2,
    {
        StaticallyAllocatedInstanceTrait::<T>::init_storage_using_trait_default_construct_trait::<N>(
            storage as *mut [i8; N],
        );
    }
}

impl LazyInstanceImplHeapBase {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_3::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyRecursiveMutex {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_2::<16>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_3::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_2::<312>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_2::<312>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_2::<312>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H11Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H12Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H23Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, H24Trait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<Pattern, HDefaultTrait> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance_3::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<32>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>> {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<128>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckCalendar {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckCalendar_2 {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckListPattern {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplCheckNumberElements {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl LazyInstanceImplSkipResourceCheck {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<24>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

impl<T: Copy> LeakyObject<T> {
    #[inline]
    pub unsafe fn construct_page_allocator<U: Copy>(this: *mut Self, args: *mut PageAllocator, args_2: U)
    where
        T: ConstructWithPlatformAllocator<U>,
    {
        <T as ConstructWithPlatformAllocator<U>>::construct(&raw mut (*this).storage as *mut T, args, args_2);
    }
}
