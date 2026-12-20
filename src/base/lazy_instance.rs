// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::fast::scope::New;
use crate::lib::atomic::AtomicU8;
use crate::src::base::once::call_once;
use crate::src::base::platform::mutex;
use crate::src::base::platform::mutex::{Mutex, RecursiveMutex};
#[cfg(feature = "cctest")]
use crate::lib::map::MapCcTest;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorHeapBase;
#[cfg(feature = "v8")]
use crate::src::ic::ic_stats::ICStats;
#[cfg(feature = "v8")]
use crate::src::objects::js_display_names;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::{AvailableLocales, CheckCalendar, ResourceAvailableCurrencies, SkipResourceCheck};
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

// The LazyInstance<Type, Traits> class manages a single instance of Type,
// which will be lazily created on the first time it's accessed.  This class is
// useful for places you would normally use a function-level static, but you
// need to have guaranteed thread-safety.  The Type constructor will only ever
// be called once, even if two threads are racing to create the object.  Get()
// and pointer() will always return the same, completely initialized instance.
//
// LazyInstance is completely thread safe, assuming that you create it safely.
// The class was designed to be POD initialized, so it shouldn't require a
// static constructor.  It really only makes sense to declare a LazyInstance as
// a global variable using the LAZY_INSTANCE_INITIALIZER initializer.
//
// LazyInstance is similar to Singleton, except it does not have the singleton
// property.  You can have multiple LazyInstance's of the same type, and each
// will manage a unique instance.  It also preallocates the space for Type, as
// to avoid allocating the Type instance on the heap.  This may help with the
// performance of creating the instance, and reducing heap fragmentation.  This
// requires that Type be a complete type so we can determine the size. See
// notes for advanced users below for more explanations.
//
// Example usage:
//   static LazyInstance<MyClass>::type my_instance = LAZY_INSTANCE_INITIALIZER;
//   void SomeMethod() {
//     my_instance.Get().SomeMethod();  // MyClass::SomeMethod()
//
//     MyClass* ptr = my_instance.pointer();
//     ptr->DoDoDo();  // MyClass::DoDoDo
//   }
//
// Additionally you can override the way your instance is constructed by
// providing your own trait:
// Example usage:
//   struct MyCreateTrait {
//     static void Construct(void* allocated_ptr) {
//       new (allocated_ptr) MyClass(/* extra parameters... */);
//     }
//   };
//   static LazyInstance<MyClass, MyCreateTrait>::type my_instance =
//      LAZY_INSTANCE_INITIALIZER;
//
// WARNINGS:
// - This implementation of LazyInstance IS THREAD-SAFE by default. See
//   SingleThreadInitOnceTrait if you don't care about thread safety.
// - Lazy initialization comes with a cost. Make sure that you don't use it on
//   critical path. Consider adding your initialization code to a function
//   which is explicitly called once.
//
// Notes for advanced users:
// LazyInstance can actually be used in two different ways:
//
// - "Static mode" which is the default mode since it is the most efficient
//   (no extra heap allocation). In this mode, the instance is statically
//   allocated (stored in the global data section at compile time).
//   The macro LAZY_STATIC_INSTANCE_INITIALIZER (= LAZY_INSTANCE_INITIALIZER)
//   must be used to initialize static lazy instances.
//
// - "Dynamic mode". In this mode, the instance is dynamically allocated and
//   constructed (using new) by default. This mode is useful if you have to
//   deal with some code already allocating the instance for you (e.g.
//   OS::Mutex() which returns a new private OS-dependent subclass of Mutex).
//   The macro LAZY_DYNAMIC_INSTANCE_INITIALIZER must be used to initialize
//   dynamic lazy instances.

// Default to static mode.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeakyInstanceTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

// Traits that define how an instance is allocated and accessed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> StaticallyAllocatedInstanceTrait<T> {
    #[inline]
    pub unsafe fn mutable_instance<const N: usize>(storage: *mut [i8; N]) -> *mut T { storage as *mut T }

    #[inline]
    pub unsafe fn init_storage_using_trait<const N: usize, ConstructTrait: Copy>(storage: *mut [i8; N])
    where
        ConstructTrait: Construct,
    {
        <ConstructTrait as Construct>::construct(storage as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn init_storage_using_trait_default_construct_trait<const N: usize>(storage: *mut [i8; N])
    where
        T: mutex::Construct,
    {
        DefaultConstructTrait::<T>::construct_void(storage as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DefaultConstructTrait<T> {
    /// Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn construct(allocated_ptr: *mut rt::c_void)
    where
        T: json_parser::Construct,
    {
        <T as json_parser::Construct>::construct(allocated_ptr as *mut T);
    }

    #[inline]
    pub unsafe fn construct_void(allocated_ptr: *mut rt::c_void)
    where
        T: mutex::Construct,
    {
        let p = allocated_ptr as *mut T;
        *p = rt::zeroed::<T>();
        <T as mutex::Construct>::construct(p);
    }
}

pub trait Construct: Sized {
    unsafe fn construct(allocated_ptr: *mut rt::c_void);
}

impl<T: Copy> Construct for DefaultConstructTrait<T>
where
    T: json_parser::Construct,
{
    #[inline(always)]
    unsafe fn construct(allocated_ptr: *mut rt::c_void) { DefaultConstructTrait::<T>::construct(allocated_ptr) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeInitOnceTrait {
    pub _empty: u8,
}

impl ThreadSafeInitOnceTrait {
    #[inline]
    pub unsafe fn init(once: *mut AtomicU8, function: Option<unsafe fn(*mut rt::c_void)>, storage: *mut rt::c_void) {
        call_once::<rt::c_void>(once, function, storage);
    }
}

/// TODO(pliard): Handle instances destruction (using global destructors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl<T, CreateTrait> {
    pub once: AtomicU8,
    pub storage: rt::Room<T>,
    pub _of: std::marker::PhantomData<CreateTrait>,
}

#[cfg(feature = "cctest")]
pub type LazyInstanceImplString = LazyInstanceImpl<MapCcTest, DefaultConstructTrait<MapCcTest>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplHeapBase = LazyInstanceImpl<VectorHeapBase, DefaultConstructTrait<VectorHeapBase>>;

pub type LazyInstanceImplMutex = LazyInstanceImpl<Mutex, DefaultConstructTrait<Mutex>>;

impl<T: Copy> LazyInstanceImpl<T, DefaultConstructTrait<T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self { once: AtomicU8::new(), storage: rt::zeroed::<rt::Room<T>>(), _of: std::marker::PhantomData }
    }
}

pub type LazyInstanceImplRecursiveMutex = LazyInstanceImpl<RecursiveMutex, DefaultConstructTrait<RecursiveMutex>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplResourceAvailableCurrencies =
    LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplCalendarCache = LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplCollatorAvailableLocales =
    LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplDateFormatCache = LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplDateTimePatternGeneratorCache =
    LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplPatternItems = LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplPluralRulesAvailableLocales =
    LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplSpecialTimeZoneMap =
    LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplUnitFactory = LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplICStats = LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplCheckCalendar =
    LazyInstanceImpl<AvailableLocales<CheckCalendar>, DefaultConstructTrait<AvailableLocales<CheckCalendar>>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplCheckCalendar_2 = LazyInstanceImpl<
    AvailableLocales<js_display_names::CheckCalendar>,
    DefaultConstructTrait<AvailableLocales<js_display_names::CheckCalendar>>,
>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplCheckListPattern =
    LazyInstanceImpl<AvailableLocales<CheckListPattern>, DefaultConstructTrait<AvailableLocales<CheckListPattern>>>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplCheckNumberElements = LazyInstanceImpl<
    AvailableLocales<CheckNumberElements>,
    DefaultConstructTrait<AvailableLocales<CheckNumberElements>>,
>;

#[cfg(feature = "v8")]
pub type LazyInstanceImplSkipResourceCheck =
    LazyInstanceImpl<AvailableLocales<SkipResourceCheck>, DefaultConstructTrait<AvailableLocales<SkipResourceCheck>>>;

impl LazyInstanceImplMutex {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<Mutex>::init_storage_using_trait::<8, DefaultConstructTrait<Mutex>>(
            storage as *mut [i8; 8],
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

impl<T: Copy, CreateTrait: Copy> LazyInstanceImpl<T, CreateTrait> {
    #[inline]
    pub unsafe fn pointer<const N: usize>(this: *mut Self) -> *mut T
    where
        Self: Init,
    {
        <Self as Init>::init(this);
        StaticallyAllocatedInstanceTrait::<T>::mutable_instance::<N>(&raw mut (*this).storage as *mut [i8; N])
    }
}

pub trait Init: Sized {
    unsafe fn init(this: *const Self);
}

#[cfg(feature = "cctest")]
impl Init for LazyInstanceImplString {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplString::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplHeapBase {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplHeapBase::init(this) }
}

impl Init for LazyInstanceImplMutex {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplMutex::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplRecursiveMutex {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplRecursiveMutex::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplResourceAvailableCurrencies {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplResourceAvailableCurrencies::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplCalendarCache {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplCalendarCache::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplCollatorAvailableLocales {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplCollatorAvailableLocales::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplDateFormatCache {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplDateFormatCache::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplDateTimePatternGeneratorCache {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplDateTimePatternGeneratorCache::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImpl<Pattern, H11Trait> {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImpl::<Pattern, H11Trait>::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImpl<Pattern, H12Trait> {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImpl::<Pattern, H12Trait>::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImpl<Pattern, H23Trait> {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImpl::<Pattern, H23Trait>::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImpl<Pattern, H24Trait> {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImpl::<Pattern, H24Trait>::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImpl<Pattern, HDefaultTrait> {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImpl::<Pattern, HDefaultTrait>::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplPatternItems {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplPatternItems::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplPluralRulesAvailableLocales {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplPluralRulesAvailableLocales::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplSpecialTimeZoneMap {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplSpecialTimeZoneMap::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplUnitFactory {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplUnitFactory::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplICStats {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplICStats::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplCheckCalendar {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplCheckCalendar::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplCheckCalendar_2 {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplCheckCalendar_2::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplCheckListPattern {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplCheckListPattern::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplCheckNumberElements {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplCheckNumberElements::init(this) }
}

#[cfg(feature = "v8")]
impl Init for LazyInstanceImplSkipResourceCheck {
    #[inline(always)]
    unsafe fn init(this: *const Self) { LazyInstanceImplSkipResourceCheck::init(this) }
}

/// LeakyObject<T> wraps an object of type T, which is initialized in the
/// constructor but never destructed. Thus LeakyObject<T> is trivially
/// destructible and can be used in static (lazily initialized) variables.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeakyObject<T> {
    pub storage: rt::Room<T>,
}

impl<T: Copy> LeakyObject<T> {
    #[inline]
    pub unsafe fn construct_2(this: *mut Self)
    where
        T: New,
    {
        rt::new_at(&raw mut (*this).storage as *mut T, <T as New>::new());
    }

    #[inline]
    pub unsafe fn construct_3(this: *mut Self)
    where
        T: json_parser::Construct,
    {
        <T as json_parser::Construct>::construct(&raw mut (*this).storage as *mut T);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        T: mutex::Construct,
    {
        let p = &raw mut (*this).storage as *mut T;
        *p = rt::zeroed::<T>();
        <T as mutex::Construct>::construct(p);
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut T { &raw mut (*this).storage as *mut T }
}
