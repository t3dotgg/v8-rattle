// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::unordered_map::__Cr_unordered_map_1adad;
use crate::src::base::once::CallOnce_void_ptr;
use crate::src::base::platform::mutex::{Mutex, RecursiveMutex};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
#[cfg(feature = "cctest")]
use crate::lib::map::map_string_CcTest_ptr;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::vector_HeapBase_ptr;
#[cfg(feature = "v8")]
use crate::src::ic::ic_stats::ICStats;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::{
    CheckCalendar, Intl_AvailableLocales, Intl_SkipResourceCheck, ResourceAvailableCurrencies,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_collator::CollatorAvailableLocales;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{
    CalendarCache, DateFormatCache, DateTimePatternGeneratorCache, H11Trait, H12Trait, H23Trait, H24Trait,
    HDefaultTrait, Pattern, PatternItems, SpecialTimeZoneMap,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_list_format::CheckListPattern;
#[cfg(feature = "v8")]
use crate::src::objects::js_number_format::{CheckNumberElements, UnitFactory};
#[cfg(feature = "v8")]
use crate::src::objects::js_plural_rules::PluralRulesAvailableLocales;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeakyInstanceTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StaticallyAllocatedInstanceTrait<T> {
    #[inline]
    pub unsafe fn MutableInstance<const N: usize>(storage: *mut [i8; N]) -> *mut T { storage as *mut T }
}

impl StaticallyAllocatedInstanceTrait<Mutex> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_DefaultConstructTrait_Mutex(storage: *mut [i8; 8]) {
        DefaultConstructTrait::<Mutex>::base_Construct_void_ptr_53d0c(storage as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl DefaultConstructTrait<Mutex> {
    // Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn base_Construct_void_ptr_53d0c(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Mutex;
        Mutex::ctor(p_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeInitOnceTrait {
    pub _empty: u8,
}

impl ThreadSafeInitOnceTrait {
    #[inline]
    pub unsafe fn Init_fn_void_ptr(
        once: *mut __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>,
        function: Option<unsafe fn(*mut rt::c_void)>,
        storage: *mut rt::c_void,
    ) {
        CallOnce_void_ptr(once, function, storage);
    }
}

// TODO(pliard): Handle instances destruction (using global destructors).
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl<T, CreateTrait, const N: usize> {
    pub once_: __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>,
    pub pad_1: [u8; 7],
    pub storage_: [i8; N],
    pub _of: std::marker::PhantomData<(T, CreateTrait)>,
}

#[cfg(feature = "cctest")]
pub type LazyInstanceImpl_e29e =
    LazyInstanceImpl<map_string_CcTest_ptr, DefaultConstructTrait<map_string_CcTest_ptr>, 24>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_ae3c = LazyInstanceImpl<vector_HeapBase_ptr, DefaultConstructTrait<vector_HeapBase_ptr>, 24>;

pub type LazyMutex = LazyInstanceImpl<Mutex, DefaultConstructTrait<Mutex>, 8>;

impl<T: Copy, const N: usize> LazyInstanceImpl<T, DefaultConstructTrait<T>, N> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            once_: __Cr_atomic_d82f7::<u8, __Cr___atomic_base_b8bb1<u8>>::__Cr_new_81875(),
            pad_1: [0; 7],
            storage_: [0; N],
            _of: std::marker::PhantomData,
        }
    }
}

pub type LazyRecursiveMutex = LazyInstanceImpl<RecursiveMutex, DefaultConstructTrait<RecursiveMutex>, 16>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_7b35 =
    LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>, 24>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_CalendarCache_b747 =
    LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>, 312>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_1469 =
    LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_DateFormatCache_9311 =
    LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>, 312>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_3948 =
    LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>, 312>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_Pattern_09c6 = LazyInstanceImpl<Pattern, H11Trait, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_Pattern_931b = LazyInstanceImpl<Pattern, H12Trait, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_Pattern_6f6d = LazyInstanceImpl<Pattern, H23Trait, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_Pattern_37b9 = LazyInstanceImpl<Pattern, H24Trait, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_Pattern_64a7 = LazyInstanceImpl<Pattern, HDefaultTrait, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_PatternItems_025c = LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_8e6d =
    LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>, 24>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_2e52 = LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>, 24>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_UnitFactory_8ed1 = LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>, 32>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_ICStats_713d = LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>, 128>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_cbaa = LazyInstanceImpl<
    Intl_AvailableLocales<CheckCalendar>,
    DefaultConstructTrait<Intl_AvailableLocales<CheckCalendar>>,
    24,
>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_5e58 = LazyInstanceImpl<
    Intl_AvailableLocales<crate::src::objects::js_display_names::CheckCalendar>,
    DefaultConstructTrait<Intl_AvailableLocales<crate::src::objects::js_display_names::CheckCalendar>>,
    24,
>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_82f4 = LazyInstanceImpl<
    Intl_AvailableLocales<CheckListPattern>,
    DefaultConstructTrait<Intl_AvailableLocales<CheckListPattern>>,
    24,
>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_0828 = LazyInstanceImpl<
    Intl_AvailableLocales<CheckNumberElements>,
    DefaultConstructTrait<Intl_AvailableLocales<CheckNumberElements>>,
    24,
>;

#[cfg(feature = "v8")]
pub type LazyInstanceImpl_AvailableLocales_56a3 = LazyInstanceImpl<
    Intl_AvailableLocales<Intl_SkipResourceCheck>,
    DefaultConstructTrait<Intl_AvailableLocales<Intl_SkipResourceCheck>>,
    24,
>;

impl LazyMutex {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_96ed7(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Mutex>::InitStorageUsingTrait_DefaultConstructTrait_Mutex(
            storage as *mut [i8; 8],
        );
    }

    #[inline]
    pub unsafe fn base_Init_const_94ace(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_96ed7),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_929a2(this: *mut Self) -> *mut Mutex {
        Self::base_Init_const_94ace(this);
        StaticallyAllocatedInstanceTrait::<Mutex>::MutableInstance::<8>(&raw mut (*this).storage_)
    }
}

// LeakyObject<T> wraps an object of type T, which is initialized in the
// constructor but never destructed. Thus LeakyObject<T> is trivially
// destructible and can be used in static (lazily initialized) variables.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject<T, const N: usize> {
    pub storage_: [i8; N],
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, U: Copy, V: Copy> LeakyObject<__Cr_unordered_map_1adad<T, U, V, __Cr_equal_to_7c429<T>>, 40> {
    #[inline]
    pub unsafe fn base_ctor_233_999d1(this: *mut Self) {
        rt::new_at(
            &raw mut (*this).storage_ as *mut __Cr_unordered_map_1adad<T, U, V, __Cr_equal_to_7c429<T>>,
            __Cr_unordered_map_1adad::<T, U, V, __Cr_equal_to_7c429<T>>::new(),
        );
    }
}

impl LeakyObject<RandomNumberGenerator, 24> {
    #[inline]
    pub unsafe fn base_ctor_233_024fa(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut RandomNumberGenerator;
        RandomNumberGenerator::ctor(p_1);
    }
}

impl<T: Copy, const N: usize> LeakyObject<T, N> {
    #[inline]
    pub unsafe fn base_get_79fc9(this: *mut Self) -> *mut T { &raw mut (*this).storage_ as *mut T }
}
