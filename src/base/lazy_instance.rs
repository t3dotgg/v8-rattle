// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::include::v8_maybe::New;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, RecursiveMutex};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "cctest")]
use crate::lib::map::CcTestMapType;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
#[cfg(feature = "v8")]
use crate::src::ic::ic_stats::ICStats;
#[cfg(feature = "v8")]
use crate::src::objects::js_display_names;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::{
    AvailableLocales, CheckCalendar, Key, Path, ResourceAvailableCurrencies, SkipResourceCheck,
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
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::once::call_once;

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
    pub _of: PhantomData<T>,
}

// Traits that define how an instance is allocated and accessed.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> StaticallyAllocatedInstanceTrait<T> {
    #[inline]
    pub unsafe fn mutable_instance<const N: usize>(storage: Ptr<[i8; N]>) -> Ptr<T> { storage.cast() }

    #[inline]
    pub unsafe fn init_storage_using_trait<ConstructTrait: Copy, const N: usize>(storage: Ptr<[i8; N]>)
    where
        ConstructTrait: Construct,
    {
        <ConstructTrait as Construct>::construct(storage.cast());
    }
}

pub trait Construct: Sized {
    unsafe fn construct(allocated_ptr: Ptr<rt::c_void>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> DefaultConstructTrait<T> {
    /// Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn construct(allocated_ptr: Ptr<rt::c_void>)
    where
        T: New,
    {
        rt::new_at(allocated_ptr.cast::<T>(), <T as New>::new());
    }
}

impl DefaultConstructTrait<Mutex> {
    #[inline]
    pub unsafe fn construct_mutex(allocated_ptr: Ptr<rt::c_void>) { allocated_ptr.cast::<Mutex>().construct(); }
}

#[cfg(feature = "v8")]
impl<T: Copy> DefaultConstructTrait<AvailableLocales<T>> {
    #[inline]
    pub unsafe fn construct_void(allocated_ptr: Ptr<rt::c_void>)
    where
        T: Path + Key,
    {
        allocated_ptr.cast::<AvailableLocales<T>>().construct();
    }
}

#[cfg(feature = "cctest")]
rt::forward!(DefaultConstructTrait<CcTestMapType> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_cc_test_map_type);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<vector<Ptr<HeapBase>, allocator<Ptr<HeapBase>>>> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<ResourceAvailableCurrencies> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<PatternItems> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);
rt::forward!(DefaultConstructTrait<Mutex> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_mutex);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<RecursiveMutex> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_recursive_mutex);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<CalendarCache> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_calendar_cache);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<CollatorAvailableLocales> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_collator_available_locales);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<DateFormatCache> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_date_format_cache);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<DateTimePatternGeneratorCache> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_date_time_pattern_generator_cache);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<PluralRulesAvailableLocales> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_plural_rules_available_locales);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<SpecialTimeZoneMap> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_special_time_zone_map);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<UnitFactory> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_unit_factory);
#[cfg(feature = "v8")]
rt::forward!(DefaultConstructTrait<ICStats> as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct_ic_stats);

#[cfg(feature = "v8")]
impl<T: Copy> Construct for DefaultConstructTrait<AvailableLocales<T>>
where
    T: Path + Key,
{
    #[inline(always)]
    unsafe fn construct(allocated_ptr: Ptr<rt::c_void>) {
        DefaultConstructTrait::<AvailableLocales<T>>::construct_void(allocated_ptr)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeInitOnceTrait {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl ThreadSafeInitOnceTrait {
    #[inline]
    pub unsafe fn init(
        once: Ptr<atomic<u8, __atomic_base<u8>>>,
        function: Option<unsafe fn(*mut rt::c_void)>,
        storage: Ptr<rt::c_void>,
    ) {
        call_once(once, function, storage);
    }
}

/// TODO(pliard): Handle instances destruction (using global destructors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl<T, CreateTrait> {
    pub once: atomic<u8, __atomic_base<u8>>,
    pub storage: rt::Room<T>,
    pub _of: PhantomData<CreateTrait>,
}

#[cfg(feature = "v8")]
pub type LazyInstanceImplHeapBase = LazyInstanceImpl<
    vector<Ptr<HeapBase>, allocator<Ptr<HeapBase>>>,
    DefaultConstructTrait<vector<Ptr<HeapBase>, allocator<Ptr<HeapBase>>>>,
>;

pub type LazyMutex = LazyInstanceImpl<Mutex, DefaultConstructTrait<Mutex>>;

impl<T: Copy> LazyInstanceImpl<T, DefaultConstructTrait<T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { once: atomic::new(), storage: rt::zeroed::<rt::Room<T>>(), _of: PhantomData } }
}

pub type LazyRecursiveMutex = LazyInstanceImpl<RecursiveMutex, DefaultConstructTrait<RecursiveMutex>>;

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

impl<T: Copy, CreateTrait: Copy> LazyInstanceImpl<T, CreateTrait> {
    #[inline]
    pub unsafe fn init_instance<const N: usize>(storage: Ptr<rt::c_void>)
    where
        CreateTrait: Construct,
    {
        StaticallyAllocatedInstanceTrait::<T>::init_storage_using_trait::<CreateTrait, N>(storage.cast());
    }

    #[inline]
    pub unsafe fn pointer<const N: usize>(&self) -> Ptr<T>
    where
        Self: Init,
    {
        <Self as Init>::init(self);
        StaticallyAllocatedInstanceTrait::<T>::mutable_instance::<N>(self.storage.p().cast())
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyMutex {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<8>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }
}

#[cfg(feature = "cctest")]
rt::forward!(LazyInstanceImpl<CcTestMapType, DefaultConstructTrait<CcTestMapType>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImplHeapBase as Init: init(&self) = Self::init);
rt::forward!(LazyMutex as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyRecursiveMutex as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<ResourceAvailableCurrencies, DefaultConstructTrait<ResourceAvailableCurrencies>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<CollatorAvailableLocales, DefaultConstructTrait<CollatorAvailableLocales>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<Pattern, H11Trait> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<Pattern, H12Trait> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<Pattern, H23Trait> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<Pattern, H24Trait> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<Pattern, HDefaultTrait> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<PluralRulesAvailableLocales, DefaultConstructTrait<PluralRulesAvailableLocales>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<UnitFactory, DefaultConstructTrait<UnitFactory>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>> as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImplCheckCalendar as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImplCheckCalendar_2 as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImplCheckListPattern as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImplCheckNumberElements as Init: init(&self) = Self::init);
#[cfg(feature = "v8")]
rt::forward!(LazyInstanceImplSkipResourceCheck as Init: init(&self) = Self::init);

pub trait Init: Sized {
    unsafe fn init(&self);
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
    pub unsafe fn construct(&self)
    where
        T: New,
    {
        rt::new_at(self.storage.p().cast::<T>(), <T as New>::new());
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<T> { self.storage.p().cast() }
}

impl LeakyObject<RandomNumberGenerator> {
    #[inline]
    pub unsafe fn construct_random_number_generator(&self) {
        self.storage.p().cast::<RandomNumberGenerator>().construct();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/lazy_instance.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
