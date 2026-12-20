// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-util.h

use crate::include::v8_handle_base::IndirectHandleBase;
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
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::v8_util::{DefaultGlobalMapTraits, DefaultPersistentValueMapTraits};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_api::PhantomStdMapTraits;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::HandleScope;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::{MapIteratorUsizeI32, MapUsizeI32, ne};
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
    pub _of: std::marker::PhantomData<(K, V)>,
}

impl<K: Copy, V: Copy> StdMapTraits<K, V> {
    #[inline]
    pub unsafe fn empty(impl_: *mut map<K, usize, less<K>, allocator<pair<K, usize>>>) -> bool {
        map::<K, usize, less<K>, allocator<pair<K, usize>>>::empty(impl_)
    }

    #[inline]
    pub unsafe fn swap(
        a: *mut map<K, usize, less<K>, allocator<pair<K, usize>>>,
        b: *mut map<K, usize, less<K>, allocator<pair<K, usize>>>,
    ) {
        swap_map::<K>(a, b);
    }

    #[inline]
    pub unsafe fn begin(
        impl_: *mut map<K, usize, less<K>, allocator<pair<K, usize>>>,
    ) -> __map_iterator<__tree_iterator<__value_type<K, usize>, *mut __tree_node<__value_type<K, usize>, pair<K, usize>>>>
    {
        map::<K, usize, less<K>, allocator<pair<K, usize>>>::begin_mut(impl_)
    }

    #[inline]
    pub unsafe fn end(
        impl_: *mut map<K, usize, less<K>, allocator<pair<K, usize>>>,
    ) -> __map_iterator<__tree_iterator<__value_type<K, usize>, *mut __tree_node<__value_type<K, usize>, pair<K, usize>>>>
    {
        map::<K, usize, less<K>, allocator<pair<K, usize>>>::end_mut(impl_)
    }

    #[inline]
    pub unsafe fn value(
        it: __map_iterator<
            __tree_iterator<__value_type<K, usize>, *mut __tree_node<__value_type<K, usize>, pair<K, usize>>>,
        >,
    ) -> usize {
        (*__map_iterator::<
            __tree_iterator<__value_type<K, usize>, *mut __tree_node<__value_type<K, usize>, pair<K, usize>>>,
        >::arrow(&raw const it))
        .second
    }
}

#[cfg(feature = "cctest")]
rt::forward!(DefaultPersistentValueMapTraits as DisposeCallbackData<rt::c_void>: dispose_callback_data(data: *mut rt::c_void) = Self::dispose_callback_data);
#[cfg(feature = "cctest")]
rt::forward!(DefaultGlobalMapTraits as DisposeCallbackData<rt::c_void>: dispose_callback_data(data: *mut rt::c_void) = Self::dispose_callback_data);
#[cfg(feature = "cctest")]
rt::forward!(DefaultGlobalMapTraits as Dispose: dispose(isolate: *mut Isolate, value: *mut Global<Object>, key: i32) = Self::dispose);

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
    pub isolate: *mut Isolate,
    pub impl_: map<K, usize, less<K>, allocator<pair<K, usize>>>,
    pub label: *const i8,
    pub _of: std::marker::PhantomData<(K, V, Traits)>,
}

/// Helper class for GetReference/SetWithReference. Do not use outside
/// that context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueReference<Traits> {
    pub value: usize,
    pub _of: std::marker::PhantomData<Traits>,
}

impl<Traits: Copy> PersistentValueReference<Traits> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: PERSISTENT_CONTAINER_NOT_FOUND, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_local(self, isolate: *mut Isolate) -> Local<Object> {
        Local::<Object>::make_ptr(isolate, ValueHelper::slot_as_value::<Object>(self.value as *mut usize))
    }

    #[inline]
    pub unsafe fn with_value(value: usize) -> Self { Self { value, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn assign(this: *mut Self, value: usize) { (*this).value = value; }
}

impl<Traits: Copy> PersistentValueMapBase<i32, Object, Traits> {
    /// Return size of the map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { StdMapTraits::<i32, Object>::size(&raw mut (*this).impl_) }

    /// Return whether the map holds weak persistents.
    #[inline]
    pub unsafe fn is_weak<const N: u32>(this: *mut Self) -> bool {
        !matches!(PersistentContainerCallbackType::from_raw(N), PersistentContainerCallbackType::NotWeak)
    }

    /// Get value stored in map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn get(this: *mut Self, key: i32) -> Local<Object> {
        let p = Self::from_val(StdMapTraits::<i32, Object>::get(&raw mut (*this).impl_, key));
        Local::make_ptr((*this).isolate, p)
    }

    /// Return value for key and remove it from the map.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn remove<const N: u32, T: Copy, U: Copy>(ret: *mut Global<Object>, this: *mut Self, key: i32)
    where
        Traits: DisposeCallbackData<T>,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        {
            rt::temp!(t, Global<Object>);
            Self::release::<N, T, U>(t.p(), StdMapTraits::<i32, Object>::remove(&raw mut (*this).impl_, key));
            Global::<Object>::pass(ret, t.live());
        }
    }

    /// Traverses the map repeatedly,
    /// in case side effects of disposal cause insertions.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn clear<const N: u32, T: Copy, U: Copy>(this: *mut Self)
    where
        Traits: Dispose + DisposeCallbackData<T>,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits::<i32, Object>::empty(&raw mut (*this).impl_) {
            rt::object!(impl_ = MapUsizeI32::construct());
            StdMapTraits::<i32, Object>::swap(&raw mut (*this).impl_, impl_);
            let mut i = StdMapTraits::<i32, Object>::begin(impl_);
            while ne::<i32, usize, TreeNodeUsizeI32>(i, StdMapTraits::<i32, Object>::end(impl_)) {
                {
                    rt::temp!(t, Global<Object>);
                    rt::temp!(t_2, Global<Object>);
                    <Traits as Dispose>::dispose(
                        (*this).isolate,
                        {
                            Global::<Object>::pass(t_2.p(), {
                                Self::release::<N, T, U>(t.p(), StdMapTraits::<i32, Object>::value(i));
                                t.live()
                            });
                            t_2.live()
                        },
                        StdMapTraits::<i32, Object>::key(i),
                    );
                }
                MapIteratorUsizeI32::inc(&raw mut i);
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
    pub unsafe fn get_reference(this: *mut Self, key: i32) -> PersistentValueReference<Traits> {
        PersistentValueReference::<Traits>::with_value(StdMapTraits::<i32, Object>::get(&raw mut (*this).impl_, key))
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn destroy<const N: u32, T: Copy, U: Copy>(this: *mut Self)
    where
        Traits: Dispose + DisposeCallbackData<T>,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        Self::clear::<N, T, U>(this);
        MapUsizeI32::destroy_2::<allocator<TreeNodeUsizeI32>>(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn from_val(v: usize) -> *mut Object { ValueHelper::slot_as_value::<Object>(v as *mut usize) }

    #[inline]
    pub unsafe fn leak(persistent: *mut Global<Object>) -> usize {
        *IndirectHandleBase::slot_mut(&raw mut (*persistent).base.base) as usize
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn remove_weak(this: *mut Self, key: *const i32) {
        rt::scoped!(Global<Object>, p = Global::<Object>::new());
        *IndirectHandleBase::slot_mut(&raw mut p.base.base) =
            StdMapTraits::<i32, Object>::remove(&raw mut (*this).impl_, *key) as *mut usize;
        PersistentBase::<Object>::reset(&raw mut p.base);
    }
}

impl<K: Copy, V: Copy, Traits: Copy> PersistentValueMapBase<K, V, Traits> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        map::<K, usize, less<K>, allocator<pair<K, usize>>>::construct(&raw mut (*this).impl_);
        (*this).label = std::ptr::null::<i8>();
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut map<K, usize, less<K>, allocator<pair<K, usize>>> {
        &raw mut (*this).impl_
    }

    #[inline]
    pub unsafe fn clear_and_leak(persistent: *mut Global<V>) -> usize {
        let address = *IndirectHandleBase::slot_mut(&raw mut (*persistent).base.base);
        IndirectHandleBase::clear(&raw mut (*persistent).base.base);
        address as usize
    }

    /// Return a container value as Global and make sure the weak
    /// callback is properly disposed of. All remove functionality should go
    /// through this.
    #[inline]
    pub unsafe fn release<const N: u32, T: Copy, U: Copy>(ret: *mut Global<V>, v: usize)
    where
        Traits: DisposeCallbackData<T>,
        PersistentBase<V>: ClearWeak<T, U>,
    {
        rt::scoped!(Global<V>, p = Global::<V>::new());
        *IndirectHandleBase::slot_mut(&raw mut p.base.base) = v as *mut usize;
        if !matches!(PersistentContainerCallbackType::from_raw(N), PersistentContainerCallbackType::NotWeak)
            && PersistentBase::<V>::is_weak(&raw const p.base)
        {
            <Traits as DisposeCallbackData<T>>::dispose_callback_data(
                <PersistentBase<V> as ClearWeak<T, U>>::clear_weak(&raw mut p.base),
            );
        }
        Global::<V>::pass(ret, &raw mut p);
    }

    #[inline]
    pub unsafe fn annotate_strong_retainer(this: *mut Self, persistent: *mut Global<V>) {
        PersistentBase::<V>::annotate_strong_retainer(persistent as *mut PersistentBase<V>, (*this).label);
    }
}

pub trait Dispose: Sized {
    unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<Object>, key: i32);
}

pub trait ClearWeak<T, P>: Sized {
    unsafe fn clear_weak(this: *mut Self) -> *mut T;
}

pub trait DisposeCallbackData<T>: Sized {
    unsafe fn dispose_callback_data(data: *mut T);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalValueMap<Traits> {
    pub base: PersistentValueMapBase<i32, Object, Traits>,
    pub _of: std::marker::PhantomData<Traits>,
}

impl<Traits: Copy> GlobalValueMap<Traits> {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn destroy<const N: u32, T: Copy, U: Copy>(this: *mut Self)
    where
        Traits: Dispose + DisposeCallbackData<T>,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        PersistentValueMapBase::<i32, Object, Traits>::destroy::<N, T, U>(
            this as *mut PersistentValueMapBase<i32, Object, Traits>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase::<i32, Object, Traits>::construct(
            this as *mut PersistentValueMapBase<i32, Object, Traits>,
            isolate,
        );
    }

    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn set(ret: *mut Global<Object>, this: *mut Self, key: *const i32, value: Local<Object>)
    where
        Self: SetUnique,
    {
        rt::scoped!(
            Global<Object>,
            persistent = Global::<Object>::with_isolate(
                PersistentValueMapBase::<i32, Object, Traits>::isolate(
                    this as *mut PersistentValueMapBase<i32, Object, Traits>
                ),
                value
            )
        );
        <Self as SetUnique>::set_unique(ret, this, key, &raw mut persistent);
    }

    /// Put a value into the map and update the reference.
    /// Restrictions of get_reference apply here as well.
    #[inline]
    pub unsafe fn set_global(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        value: *mut Global<Object>,
        reference: *mut PersistentValueReference<Traits>,
    ) where
        Self: SetUnique,
    {
        PersistentValueReference::<Traits>::assign(
            reference,
            PersistentValueMapBase::<i32, Object, Traits>::leak(value),
        );
        <Self as SetUnique>::set_unique(ret, this, key, value);
    }
}

pub trait SetUnique: Sized {
    unsafe fn set_unique(ret: *mut Global<Object>, this: *mut Self, key: *const i32, persistent: *mut Global<Object>);
}

#[cfg(feature = "cctest")]
rt::forward!(GlobalValueMap<PhantomStdMapTraits> as SetUnique: set_unique(ret: *mut Global<Object>, this: *mut Self, key: *const i32, persistent: *mut Global<Object>) = GlobalValueMap::<PhantomStdMapTraits>::set_unique);
#[cfg(feature = "cctest")]
rt::forward!(GlobalValueMap<DefaultGlobalMapTraits> as SetUnique: set_unique(ret: *mut Global<Object>, this: *mut Self, key: *const i32, persistent: *mut Global<Object>) = GlobalValueMap::<DefaultGlobalMapTraits>::set_unique);
