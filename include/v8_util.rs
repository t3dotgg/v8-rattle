// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-util.h

use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::functional::less;
use crate::lib::map::{__map_iterator, map, swap_map};
use crate::lib::memory::allocator;
use crate::lib::tree::{__tree_iterator, __tree_node};
use crate::lib::utility::pair;
use crate::opaque::__value_type;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::v8_util::{DefaultGlobalMapTraits, DefaultPersistentValueMapTraits};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_api::PhantomStdMapTraits;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::HandleScope;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::{MapUsizeI32, ne};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::TreeNodeUsizeI32;

pub const PERSISTENT_CONTAINER_NOT_FOUND: usize = 0;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PersistentContainerCallbackType {
    NotWeak,
    /// These correspond to v8::WeakCallbackType
    WeakWithParameter,
    WeakWithInternalFields,
}

impl PersistentContainerCallbackType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::WeakWithInternalFields as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// A default trait implementation for PersistentValueMap which uses std::map
/// as a backing map.
///
/// Users will have to implement their own weak callbacks & dispose traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdMapTraits<K, V> {
    pub _empty: u8,
    pub _of: PhantomData<(K, V)>,
}

impl<K: Copy, V: Copy> StdMapTraits<K, V> {
    #[inline]
    pub unsafe fn empty(impl_: Ptr<map<K, usize, less<K>, allocator<pair<K, usize>>>>) -> bool { impl_.empty() }

    #[inline]
    pub unsafe fn swap(
        a: Ptr<map<K, usize, less<K>, allocator<pair<K, usize>>>>,
        b: Ptr<map<K, usize, less<K>, allocator<pair<K, usize>>>>,
    ) {
        swap_map(a, b);
    }

    #[inline]
    pub unsafe fn begin(
        impl_: Ptr<map<K, usize, less<K>, allocator<pair<K, usize>>>>,
    ) -> __map_iterator<__tree_iterator<__value_type<K, usize>, Ptr<__tree_node<__value_type<K, usize>, pair<K, usize>>>>>
    {
        impl_.begin_mut()
    }

    #[inline]
    pub unsafe fn end(
        impl_: Ptr<map<K, usize, less<K>, allocator<pair<K, usize>>>>,
    ) -> __map_iterator<__tree_iterator<__value_type<K, usize>, Ptr<__tree_node<__value_type<K, usize>, pair<K, usize>>>>>
    {
        impl_.end_mut()
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn value(
        it: __map_iterator<
            __tree_iterator<__value_type<K, usize>, Ptr<__tree_node<__value_type<K, usize>, pair<K, usize>>>>,
        >,
    ) -> usize {
        it.arrow().second
    }
}

#[cfg(feature = "cctest")]
rt::forward!(DefaultPersistentValueMapTraits as DisposeCallbackData<rt::c_void>: dispose_callback_data(data: Ptr<rt::c_void>) = Self::dispose_callback_data);
#[cfg(feature = "cctest")]
rt::forward!(DefaultGlobalMapTraits as DisposeCallbackData<rt::c_void>: dispose_callback_data(data: Ptr<rt::c_void>) = Self::dispose_callback_data);
#[cfg(feature = "cctest")]
rt::forward!(DefaultGlobalMapTraits as Dispose: dispose(isolate: Ptr<Isolate>, value: Ptr<Global<Object>>, key: i32) = Self::dispose);

/// A map wrapper that allows using Global as a mapped value.
/// C++11 embedders don't need this class, as they can use Global
/// directly in std containers.
///
/// The map relies on a backing map, whose type and accessors are described
/// by the Traits class. The backing map will handle values of type
/// PersistentContainerValue, with all conversion into and out of V8
/// handles being transparently handled by this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase<K, V, Traits> {
    pub isolate: Ptr<Isolate>,
    pub impl_: map<K, usize, less<K>, allocator<pair<K, usize>>>,
    pub label: Ptr<i8>,
    pub _of: PhantomData<(K, V, Traits)>,
}

/// Helper class for GetReference/SetWithReference. Do not use outside
/// that context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueReference<Traits> {
    pub value: usize,
    pub _of: PhantomData<Traits>,
}

impl<Traits: Copy> PersistentValueReference<Traits> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: PERSISTENT_CONTAINER_NOT_FOUND, _of: PhantomData } }

    #[inline]
    pub unsafe fn new_local(self, isolate: Ptr<Isolate>) -> Local<Object> {
        Local::make_ptr(isolate, ValueHelper::slot_as_value::<Object>(Ptr::new(self.value as *mut usize)))
    }

    #[inline]
    pub unsafe fn with_value(value: usize) -> Self { Self { value, _of: PhantomData } }

    #[inline]
    pub unsafe fn assign(&self, value: usize) { self.m().value = value; }
}

impl<Traits: Copy> PersistentValueMapBase<i32, Object, Traits> {
    /// Return size of the map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn size(&self) -> usize { StdMapTraits::<i32, Object>::size(self.impl_.p()) }

    /// Return whether the map holds weak persistents.
    #[inline]
    pub unsafe fn is_weak<const N: u32>(&self) -> bool {
        !matches!(PersistentContainerCallbackType::from_raw(N), PersistentContainerCallbackType::NotWeak)
    }

    /// Get value stored in map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn get(&self, key: i32) -> Local<Object> {
        let p = Self::from_val(StdMapTraits::<i32, Object>::get(self.impl_.p(), key));
        Local::make_ptr(self.isolate, p)
    }

    /// Return value for key and remove it from the map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn remove<const N: u32, T: Copy, U: Copy>(&self, ret: Ptr<Global<Object>>, key: i32)
    where
        Traits: DisposeCallbackData<T>,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        rt::object!(
            Global<Object>,
            t = Self::release::<N, T, U>(StdMapTraits::<i32, Object>::remove(self.impl_.p(), key))
        );
        t.pass(ret);
    }

    /// Traverses the map repeatedly,
    /// in case side effects of disposal cause insertions.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn clear<const N: u32, T: Copy, U: Copy>(&self)
    where
        Traits: DisposeCallbackData<T> + Dispose,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits::<i32, Object>::empty(self.impl_.p()) {
            rt::object!(impl_ = MapUsizeI32::construct());
            StdMapTraits::<i32, Object>::swap(self.impl_.p(), impl_);
            let i = StdMapTraits::<i32, Object>::begin(impl_);
            while ne(i, StdMapTraits::<i32, Object>::end(impl_)) {
                {
                    let isolate = self.isolate;
                    rt::object!(Global<Object>, t = Self::release::<N, T, U>(StdMapTraits::<i32, Object>::value(i)));
                    rt::object!(Global<Object>, t_2 = t.pass());
                    <Traits as Dispose>::dispose(isolate, t_2, StdMapTraits::<i32, Object>::key(i));
                }
                i.inc();
            }
        }
    }

    /// Get a reference to a map value. This enables fast, repeated access
    /// to a value stored in the map while the map remains unchanged.
    ///
    /// Careful: This is potentially unsafe, so please use with care.
    /// The value will become invalid if the value for this key changes
    /// in the underlying map, as a result of Set or Remove for the same
    /// key; as a result of the weak callback for the same key; or as a
    /// result of calling Clear() or destruction of the map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn get_reference(&self, key: i32) -> PersistentValueReference<Traits> {
        PersistentValueReference::with_value(StdMapTraits::<i32, Object>::get(self.impl_.p(), key))
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn destroy<const N: u32, T: Copy, U: Copy>(&self)
    where
        Traits: DisposeCallbackData<T> + Dispose,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        self.clear::<N, T, U>();
        self.impl_.destroy_3::<allocator<TreeNodeUsizeI32>>();
    }

    #[inline]
    pub unsafe fn from_val(v: usize) -> Ptr<Object> { ValueHelper::slot_as_value::<Object>(Ptr::new(v as *mut usize)) }

    #[inline]
    pub unsafe fn leak(persistent: Ptr<Global<Object>>) -> usize { (*persistent.slot_mut()).raw() as usize }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn remove_weak(&self, key: Ptr<i32>) {
        rt::scoped!(Global<Object>, p = Global::<Object>::new());
        *p.slot_mut().m() = Ptr::new(StdMapTraits::<i32, Object>::remove(self.impl_.p(), *key) as *mut usize);
        p.reset();
    }
}

impl<K: Copy, V: Copy, Traits: Copy> PersistentValueMapBase<K, V, Traits> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.impl_.construct();
        self.m().label = Ptr::null();
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn impl_(&self) -> Ptr<map<K, usize, less<K>, allocator<pair<K, usize>>>> { self.impl_.p() }

    #[inline]
    pub unsafe fn clear_and_leak(persistent: Ptr<Global<V>>) -> usize {
        let address = *persistent.slot_mut();
        persistent.clear();
        address.raw() as usize
    }

    /// Return a container value as Global and make sure the weak
    /// callback is properly disposed of. All remove functionality should go
    /// through this.
    #[inline]
    pub unsafe fn release<const N: u32, T: Copy, U: Copy>(ret: Ptr<Global<V>>, v: usize)
    where
        Traits: DisposeCallbackData<T>,
        PersistentBase<V>: ClearWeak<T, U>,
    {
        rt::scoped!(Global<V>, p = Global::<V>::new());
        *p.slot_mut().m() = Ptr::new(v as *mut usize);
        if !matches!(PersistentContainerCallbackType::from_raw(N), PersistentContainerCallbackType::NotWeak)
            && p.is_weak()
        {
            <Traits as DisposeCallbackData<T>>::dispose_callback_data(
                <PersistentBase<V> as ClearWeak<T, U>>::clear_weak(&p),
            );
        }
        p.pass(ret);
    }

    #[inline]
    pub unsafe fn annotate_strong_retainer(&self, persistent: Ptr<Global<V>>) {
        persistent.annotate_strong_retainer(self.label);
    }
}

pub trait Dispose: Sized {
    unsafe fn dispose(isolate: Ptr<Isolate>, value: Ptr<Global<Object>>, key: i32);
}

pub trait ClearWeak<T, P>: Sized {
    unsafe fn clear_weak(&self) -> Ptr<T>;
}

pub trait DisposeCallbackData<T>: Sized {
    unsafe fn dispose_callback_data(data: Ptr<T>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalValueMap<Traits> {
    pub base: PersistentValueMapBase<i32, Object, Traits>,
    pub _of: PhantomData<Traits>,
}

rt::derives!([Traits: Copy] GlobalValueMap<Traits>, base: PersistentValueMapBase<i32, Object, Traits>);

impl<Traits: Copy> GlobalValueMap<Traits> {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn destroy<const N: u32, T: Copy, U: Copy>(&self)
    where
        Traits: DisposeCallbackData<T> + Dispose,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        PersistentValueMapBase::<i32, Object, Traits>::destroy::<N, T, U>(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        PersistentValueMapBase::<i32, Object, Traits>::construct(self, isolate);
    }

    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn set(&self, ret: Ptr<Global<Object>>, key: Ptr<i32>, value: Local<Object>)
    where
        Self: SetUnique,
    {
        rt::scoped!(Global<Object>, persistent = Global::with_isolate(self.isolate(), value));
        <Self as SetUnique>::set_unique(self, ret, key, persistent.p());
    }

    /// Put a value into the map and update the reference.
    /// Restrictions of get_reference apply here as well.
    #[inline]
    pub unsafe fn set_global(
        &self,
        ret: Ptr<Global<Object>>,
        key: Ptr<i32>,
        value: Ptr<Global<Object>>,
        reference: Ptr<PersistentValueReference<Traits>>,
    ) where
        Self: SetUnique,
    {
        reference.assign(PersistentValueMapBase::<i32, Object, Traits>::leak(value));
        <Self as SetUnique>::set_unique(self, ret, key, value);
    }
}

pub trait SetUnique: Sized {
    unsafe fn set_unique(&self, ret: Ptr<Global<Object>>, key: Ptr<i32>, persistent: Ptr<Global<Object>>);
}

#[cfg(feature = "cctest")]
rt::forward!(GlobalValueMap<PhantomStdMapTraits> as SetUnique: set_unique(&self, ret: Ptr<Global<Object>>, key: Ptr<i32>, persistent: Ptr<Global<Object>>) = Self::set_unique);
#[cfg(feature = "cctest")]
rt::forward!(GlobalValueMap<DefaultGlobalMapTraits> as SetUnique: set_unique(&self, ret: Ptr<Global<Object>>, key: Ptr<i32>, persistent: Ptr<Global<Object>>) = Self::set_unique);
