// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-util.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{ClearWeak, Global, PersistentBase};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::functional::less;
use crate::lib::map::{MapUsizeI32, MapUsizeString, __map_iterator, eq, map, ne, swap_map};
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorUsizeI32, TreeIteratorUsizeString, TreeNodeUsizeI32, __tree_iterator, __tree_node};
use crate::lib::utility::{
    PairStringBasicStringConstUsize, PairStringValueTypeTreeIteratorMapIteratorUsize, make_pair, make_pair_string, pair,
};
use crate::opaque::{ValueTypeUsize, __value_type};
use crate::test_::cctest::test_api::{PhantomStdMapTraits, WeakCallbackDataType};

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
    pub const fn persistent_container_callback_type(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// *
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

pub type StdMapTraitsString = StdMapTraits<basic_string<i8>, Value>;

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
        map::<K, usize, less<K>, allocator<pair<K, usize>>>::begin(impl_)
    }

    #[inline]
    pub unsafe fn end(
        impl_: *mut map<K, usize, less<K>, allocator<pair<K, usize>>>,
    ) -> __map_iterator<__tree_iterator<__value_type<K, usize>, *mut __tree_node<__value_type<K, usize>, pair<K, usize>>>>
    {
        map::<K, usize, less<K>, allocator<pair<K, usize>>>::end(impl_)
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

impl StdMapTraits<i32, Object> {
    #[inline]
    pub unsafe fn size(impl_: *mut MapUsizeI32) -> usize { MapUsizeI32::size(impl_) }

    #[inline]
    pub unsafe fn key(it: __map_iterator<TreeIteratorUsizeI32>) -> i32 {
        (*__map_iterator::<TreeIteratorUsizeI32>::arrow(&raw const it)).first
    }

    #[inline]
    pub unsafe fn set(impl_: *mut MapUsizeI32, key: i32, value: usize) -> usize {
        let res = MapUsizeI32::insert_pair::<TreeNodeUsizeI32, ()>(impl_, &mut make_pair::<i32, usize>(key, value));
        let mut old_value = PERSISTENT_CONTAINER_NOT_FOUND;
        if !res.second {
            old_value = (*__map_iterator::<TreeIteratorUsizeI32>::arrow(&raw const res.first)).second;
            (*__map_iterator::<TreeIteratorUsizeI32>::arrow(&raw const res.first)).second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn get(impl_: *mut MapUsizeI32, key: i32) -> usize {
        let it = MapUsizeI32::find(impl_, &raw const key);
        if eq::<i32, usize, TreeNodeUsizeI32>(it, MapUsizeI32::end(impl_)) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        (*__map_iterator::<TreeIteratorUsizeI32>::arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn remove(impl_: *mut MapUsizeI32, key: i32) -> usize {
        let it = MapUsizeI32::find(impl_, &raw const key);
        if eq::<i32, usize, TreeNodeUsizeI32>(it, MapUsizeI32::end(impl_)) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        let value = (*__map_iterator::<TreeIteratorUsizeI32>::arrow(&raw const it)).second;
        MapUsizeI32::erase_tree_iterator::<TreeNodeUsizeI32>(impl_, it);
        value
    }
}

impl StdMapTraitsString {
    #[inline]
    pub unsafe fn key(ret: *mut basic_string<i8>, it: __map_iterator<TreeIteratorUsizeString>) {
        <basic_string<i8>>::construct_copy(
            ret,
            &raw const (*__map_iterator::<TreeIteratorUsizeString>::arrow(&raw const it)).first,
        );
    }

    #[inline]
    pub unsafe fn set(impl_: *mut MapUsizeString, key: *mut basic_string<i8>, mut value: usize) -> usize {
        let res: PairStringValueTypeTreeIteratorMapIteratorUsize = {
            rt::temp!(t, PairStringBasicStringConstUsize);
            make_pair_string::<usize>(t.p(), key, &raw mut value);
            MapUsizeString::insert(impl_, t.live())
        };
        let mut old_value = PERSISTENT_CONTAINER_NOT_FOUND;
        if !res.second {
            old_value = (*__map_iterator::<TreeIteratorUsizeString>::arrow(&raw const res.first)).second;
            (*__map_iterator::<TreeIteratorUsizeString>::arrow(&raw const res.first)).second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn remove(impl_: *mut MapUsizeString, key: *mut basic_string<i8>) -> usize {
        let it = MapUsizeString::find(impl_, key);
        if eq::<basic_string<i8>, usize, __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>>(
            it,
            MapUsizeString::end(impl_),
        ) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        let value = (*__map_iterator::<TreeIteratorUsizeString>::arrow(&raw const it)).second;
        MapUsizeString::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(impl_, it);
        value
    }
}

/// *
/// A default trait implementation for PersistentValueMap, which inherits
/// a std:map backing map from StdMapTraits and holds non-weak persistent
/// objects and has no special Dispose handling.
///
/// You should not derive from this class, since MapType depends on the
/// surrounding class, and hence a subclass cannot simply inherit the methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPersistentValueMapTraits {
    pub _empty: u8,
}

impl DefaultPersistentValueMapTraits {
    /// Weak callback & friends:
    pub const CALLBACK_TYPE: PersistentContainerCallbackType = PersistentContainerCallbackType::NotWeak;

    #[inline]
    pub unsafe fn weak_callback_parameter(
        map: *mut PersistentValueMap,
        key: *const basic_string<i8>,
        value: Local<Value>,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn map_from_weak_callback_info(
        data: *const WeakCallbackInfo<(), rt::c_void>,
    ) -> *mut PersistentValueMap {
        std::ptr::null_mut::<PersistentValueMap>()
    }

    #[inline]
    pub unsafe fn key_from_weak_callback_info(
        ret: *mut basic_string<i8>,
        data: *const WeakCallbackInfo<(), rt::c_void>,
    ) {
        <basic_string<i8>>::construct(ret);
    }

    #[inline]
    pub unsafe fn dispose_callback_data(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<Value>, key: *mut basic_string<i8>) {}
}

pub trait DisposeCallbackData<T>: Sized {
    unsafe fn dispose_callback_data(data: *mut T);
}

impl DisposeCallbackData<rt::c_void> for DefaultPersistentValueMapTraits {
    #[inline(always)]
    unsafe fn dispose_callback_data(data: *mut rt::c_void) {
        DefaultPersistentValueMapTraits::dispose_callback_data(data)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalMapTraits {
    pub _empty: u8,
}

impl DefaultGlobalMapTraits {
    /// Weak callback & friends:
    pub const CALLBACK_TYPE: PersistentContainerCallbackType = PersistentContainerCallbackType::NotWeak;

    #[inline]
    pub unsafe fn weak_callback_parameter(
        map: *mut GlobalValueMap<Self>,
        key: *const i32,
        value: Local<Object>,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn map_from_weak_callback_info(
        data: *const WeakCallbackInfo<(), rt::c_void>,
    ) -> *mut GlobalValueMap<Self> {
        std::ptr::null_mut::<GlobalValueMap<Self>>()
    }

    #[inline]
    pub unsafe fn key_from_weak_callback_info(data: *const WeakCallbackInfo<(), rt::c_void>) -> i32 { 0 }

    #[inline]
    pub unsafe fn dispose_callback_data(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<Object>, key: i32) {}
}

impl DisposeCallbackData<rt::c_void> for DefaultGlobalMapTraits {
    #[inline(always)]
    unsafe fn dispose_callback_data(data: *mut rt::c_void) { DefaultGlobalMapTraits::dispose_callback_data(data) }
}

pub trait Dispose: Sized {
    unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<Object>, key: i32);
}

impl Dispose for DefaultGlobalMapTraits {
    #[inline(always)]
    unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<Object>, key: i32) {
        DefaultGlobalMapTraits::dispose(isolate, value, key)
    }
}

/// *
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

pub type PersistentValueMapBaseI32PhantomStdMapTraits = PersistentValueMapBase<i32, Object, PhantomStdMapTraits>;

pub type PersistentValueMapBaseI32DefaultGlobalMapTraits = PersistentValueMapBase<i32, Object, DefaultGlobalMapTraits>;

pub type PersistentValueMapBaseString =
    PersistentValueMapBase<basic_string<i8>, Value, DefaultPersistentValueMapTraits>;

/// *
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
    /// *
    /// Return size of the map.
    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { StdMapTraits::<i32, Object>::size(&raw mut (*this).impl_) }

    /// *
    /// Return whether the map holds weak persistents.
    #[inline]
    pub unsafe fn is_weak<const N: u32>(this: *mut Self) -> bool {
        !matches!(
            PersistentContainerCallbackType::persistent_container_callback_type(N),
            PersistentContainerCallbackType::NotWeak
        )
    }

    /// *
    /// Get value stored in map.
    #[inline]
    pub unsafe fn get(this: *mut Self, key: i32) -> Local<Object> {
        let p = Self::from_val(StdMapTraits::<i32, Object>::get(&raw mut (*this).impl_, key));
        Local::make_ptr((*this).isolate, p)
    }

    /// *
    /// Return value for key and remove it from the map.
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

    /// *
    /// Traverses the map repeatedly,
    /// in case side effects of disposal cause insertions.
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
                __map_iterator::<TreeIteratorUsizeI32>::inc(&raw mut i);
            }
        }
    }

    /// *
    /// Get a reference to a map value. This enables fast, repeated access
    /// to a value stored in the map while the map remains unchanged.
    ///
    /// Careful: This is potentially unsafe, so please use with care.
    /// The value will become invalid if the value for this key changes
    /// in the underlying map, as a result of Set or Remove for the same
    /// key; as a result of the weak callback for the same key; or as a
    /// result of calling Clear() or destruction of the map.
    #[inline]
    pub unsafe fn get_reference(this: *mut Self, key: i32) -> PersistentValueReference<Traits> {
        PersistentValueReference::<Traits>::with_value(StdMapTraits::<i32, Object>::get(&raw mut (*this).impl_, key))
    }

    #[inline]
    pub unsafe fn destroy<const N: u32, T: Copy, U: Copy>(this: *mut Self)
    where
        Traits: Dispose + DisposeCallbackData<T>,
        PersistentBase<Object>: ClearWeak<T, U>,
    {
        Self::clear::<N, T, U>(this);
        MapUsizeI32::destroy_4::<allocator<TreeNodeUsizeI32>>(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn from_val(v: usize) -> *mut Object { ValueHelper::slot_as_value::<Object>(v as *mut usize) }

    #[inline]
    pub unsafe fn leak(persistent: *mut Global<Object>) -> usize {
        *IndirectHandleBase::slot_mut(&raw mut (*persistent).base.base) as usize
    }

    #[inline]
    pub unsafe fn remove_weak(this: *mut Self, key: *const i32) {
        rt::scoped!(Global<Object>, p = Global::<Object>::new());
        *IndirectHandleBase::slot_mut(&raw mut p.base.base) =
            StdMapTraits::<i32, Object>::remove(&raw mut (*this).impl_, *key) as *mut usize;
        PersistentBase::<Object>::reset(&raw mut p.base);
    }
}

impl PersistentValueMapBaseString {
    #[inline]
    pub unsafe fn remove_string(ret: *mut Global<Value>, this: *mut Self, key: *const basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, Global<Value>);
            Self::release::<{ DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, ()>(
                t_2.p(),
                StdMapTraitsString::remove(&raw mut (*this).impl_, {
                    <basic_string<i8>>::construct_copy(t.p(), key);
                    t.live()
                }),
            );
            Global::<Value>::pass(ret, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn clear_string(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraitsString::empty(&raw mut (*this).impl_) {
            rt::object!(impl_ = MapUsizeString::construct());
            StdMapTraitsString::swap(&raw mut (*this).impl_, impl_);
            let mut i = StdMapTraitsString::begin(impl_);
            while ne::<basic_string<i8>, usize, __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>>(
                i,
                StdMapTraitsString::end(impl_),
            ) {
                {
                    rt::temp!(t, Global<Value>);
                    rt::temp!(t_2, Global<Value>);
                    rt::temp!(t_3, basic_string<i8>);
                    DefaultPersistentValueMapTraits::dispose(
                        (*this).isolate,
                        {
                            Global::<Value>::pass(t_2.p(), {
                                Self::release::<
                                    { DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 },
                                    rt::c_void,
                                    (),
                                >(t.p(), StdMapTraitsString::value(i));
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            StdMapTraitsString::key(t_3.p(), i);
                            t_3.live()
                        },
                    );
                }
                __map_iterator::<TreeIteratorUsizeString>::inc(&raw mut i);
            }
        }
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::clear_string(this);
        MapUsizeString::destroy_7(&raw mut (*this).impl_);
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

    /// *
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
        if !matches!(
            PersistentContainerCallbackType::persistent_container_callback_type(N),
            PersistentContainerCallbackType::NotWeak
        ) && PersistentBase::<V>::is_weak(&raw const p.base)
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMap {
    pub base: PersistentValueMapBaseString,
}

impl PersistentValueMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PersistentValueMapBaseString::destroy_string(this as *mut PersistentValueMapBaseString);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBaseString::construct(this as *mut PersistentValueMapBaseString, isolate);
    }

    /// *
    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn set(ret: *mut Global<Value>, this: *mut Self, key: *const basic_string<i8>, value: Local<Value>) {
        rt::scoped!(
            Global<Value>,
            persistent = Global::<Value>::with_isolate(
                PersistentValueMapBaseString::isolate(this as *mut PersistentValueMapBaseString),
                value
            )
        );
        Self::set_unique(ret, this, key, &raw mut persistent);
    }

    /// *
    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn set_unique(
        ret: *mut Global<Value>,
        this: *mut Self,
        key: *const basic_string<i8>,
        persistent: *mut Global<Value>,
    ) {
        if matches!(DefaultPersistentValueMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            PersistentValueMapBaseString::annotate_strong_retainer(
                this as *mut PersistentValueMapBaseString,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType = if matches!(
                DefaultPersistentValueMapTraits::CALLBACK_TYPE,
                PersistentContainerCallbackType::WeakWithInternalFields
            ) {
                WeakCallbackType::InternalFields
            } else {
                WeakCallbackType::Parameter
            };
            let value = Local::<Value>::make_persistent_base(
                PersistentValueMapBaseString::isolate(this as *mut PersistentValueMapBaseString),
                persistent as *const PersistentBase<Value>,
            );
            PersistentBase::<Value>::set_weak_with_parameter_void(
                persistent as *mut PersistentBase<Value>,
                DefaultPersistentValueMapTraits::weak_callback_parameter(this, key, value),
                Some(Self::weak_callback),
                callback_type,
            );
        }
        let old_value: usize = {
            rt::temp!(t, basic_string<i8>);
            StdMapTraitsString::set(
                PersistentValueMapBaseString::impl_(this as *mut PersistentValueMapBaseString),
                {
                    <basic_string<i8>>::construct_copy(t.p(), key);
                    t.live()
                },
                PersistentValueMapBaseString::clear_and_leak(persistent),
            )
        };
        {
            rt::temp!(t, Global<Value>);
            PersistentValueMapBaseString::release::<
                { DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 },
                rt::c_void,
                (),
            >(t.p(), old_value);
            Global::<Value>::pass(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn weak_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {
        if !matches!(DefaultPersistentValueMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            let persistent_value_map = DefaultPersistentValueMapTraits::map_from_weak_callback_info(data);
            let mut key = rt::room!(basic_string<i8>);
            DefaultPersistentValueMapTraits::key_from_weak_callback_info(&raw mut key, data);
            let _key = rt::guard(&raw mut key);
            {
                rt::temp!(t, Global<Value>);
                rt::temp!(t_2, Global<Value>);
                rt::temp!(t_3, basic_string<i8>);
                DefaultPersistentValueMapTraits::dispose(
                    WeakCallbackInfo::<(), rt::c_void>::get_isolate(data),
                    {
                        Global::<Value>::pass(t_2.p(), {
                            PersistentValueMapBaseString::remove_string(
                                t.p(),
                                persistent_value_map as *mut PersistentValueMapBaseString,
                                &raw const key,
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct_copy(t_3.p(), &raw const key);
                        t_3.live()
                    },
                );
            }
        }
    }
}

impl rt::Destroy for PersistentValueMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentValueMap) { PersistentValueMap::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalValueMap<Traits> {
    pub base: PersistentValueMapBase<i32, Object, Traits>,
    pub _of: std::marker::PhantomData<Traits>,
}

impl<Traits: Copy> GlobalValueMap<Traits> {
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

    /// *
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

    /// *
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

impl GlobalValueMap<PhantomStdMapTraits> {
    /// *
    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn set_unique(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        persistent: *mut Global<Object>,
    ) {
        if matches!(PhantomStdMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            PersistentValueMapBaseI32PhantomStdMapTraits::annotate_strong_retainer(
                this as *mut PersistentValueMapBaseI32PhantomStdMapTraits,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType = if matches!(
                PhantomStdMapTraits::CALLBACK_TYPE,
                PersistentContainerCallbackType::WeakWithInternalFields
            ) {
                WeakCallbackType::InternalFields
            } else {
                WeakCallbackType::Parameter
            };
            let value = Local::<Object>::make_persistent_base(
                PersistentValueMapBaseI32PhantomStdMapTraits::isolate(
                    this as *mut PersistentValueMapBaseI32PhantomStdMapTraits,
                ),
                persistent as *const PersistentBase<Object>,
            );
            PersistentBase::<Object>::set_weak_with_parameter::<WeakCallbackDataType>(
                persistent as *mut PersistentBase<Object>,
                PhantomStdMapTraits::weak_callback_parameter(this, key, value),
                Some(Self::on_weak_callback),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<i32, Object>::set(
            PersistentValueMapBaseI32PhantomStdMapTraits::impl_(
                this as *mut PersistentValueMapBaseI32PhantomStdMapTraits,
            ),
            *key,
            PersistentValueMapBaseI32PhantomStdMapTraits::clear_and_leak(persistent),
        );
        {
            rt::temp!(t, Global<Object>);
            PersistentValueMapBaseI32PhantomStdMapTraits::release::<
                { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
                WeakCallbackDataType,
                WeakCallbackDataType,
            >(t.p(), old_value);
            Global::<Object>::pass(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn on_weak_callback(data: *const WeakCallbackInfo<WeakCallbackDataType>) {
        if !matches!(PhantomStdMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            let map = PhantomStdMapTraits::map_from_weak_callback_info(data);
            let key = PhantomStdMapTraits::key_from_weak_callback_info(data);
            PersistentValueMapBaseI32PhantomStdMapTraits::remove_weak(
                map as *mut PersistentValueMapBaseI32PhantomStdMapTraits,
                &raw const key,
            );
            <WeakCallbackInfo<WeakCallbackDataType>>::set_second_pass_callback(data, Some(Self::second_weak_callback));
        }
    }

    #[inline]
    pub unsafe fn second_weak_callback(data: *const WeakCallbackInfo<WeakCallbackDataType>) {
        PhantomStdMapTraits::dispose_weak(data);
    }
}

impl GlobalValueMap<DefaultGlobalMapTraits> {
    #[inline]
    pub unsafe fn set_unique(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        persistent: *mut Global<Object>,
    ) {
        if matches!(DefaultGlobalMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            PersistentValueMapBaseI32DefaultGlobalMapTraits::annotate_strong_retainer(
                this as *mut PersistentValueMapBaseI32DefaultGlobalMapTraits,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType = if matches!(
                DefaultGlobalMapTraits::CALLBACK_TYPE,
                PersistentContainerCallbackType::WeakWithInternalFields
            ) {
                WeakCallbackType::InternalFields
            } else {
                WeakCallbackType::Parameter
            };
            let value = Local::<Object>::make_persistent_base(
                PersistentValueMapBaseI32DefaultGlobalMapTraits::isolate(
                    this as *mut PersistentValueMapBaseI32DefaultGlobalMapTraits,
                ),
                persistent as *const PersistentBase<Object>,
            );
            PersistentBase::<Object>::set_weak_with_parameter_void(
                persistent as *mut PersistentBase<Object>,
                DefaultGlobalMapTraits::weak_callback_parameter(this, key, value),
                Some(Self::on_weak_callback),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<i32, Object>::set(
            PersistentValueMapBaseI32DefaultGlobalMapTraits::impl_(
                this as *mut PersistentValueMapBaseI32DefaultGlobalMapTraits,
            ),
            *key,
            PersistentValueMapBaseI32DefaultGlobalMapTraits::clear_and_leak(persistent),
        );
        {
            rt::temp!(t, Global<Object>);
            PersistentValueMapBaseI32DefaultGlobalMapTraits::release::<
                { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
                rt::c_void,
                (),
            >(t.p(), old_value);
            Global::<Object>::pass(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn on_weak_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {
        if !matches!(DefaultGlobalMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            let map = DefaultGlobalMapTraits::map_from_weak_callback_info(data);
            let key = DefaultGlobalMapTraits::key_from_weak_callback_info(data);
            PersistentValueMapBaseI32DefaultGlobalMapTraits::remove_weak(
                map as *mut PersistentValueMapBaseI32DefaultGlobalMapTraits,
                &raw const key,
            );
            WeakCallbackInfo::<(), rt::c_void>::set_second_pass_callback(data, Some(Self::second_weak_callback));
        }
    }

    #[inline]
    pub unsafe fn second_weak_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {}
}

impl rt::Destroy for GlobalValueMap<PhantomStdMapTraits> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalValueMap<PhantomStdMapTraits>) {
        GlobalValueMap::<PhantomStdMapTraits>::destroy::<
            { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
            WeakCallbackDataType,
            WeakCallbackDataType,
        >(this)
    }
}

pub trait SetUnique: Sized {
    unsafe fn set_unique(ret: *mut Global<Object>, this: *mut Self, key: *const i32, persistent: *mut Global<Object>);
}

impl SetUnique for GlobalValueMap<PhantomStdMapTraits> {
    #[inline(always)]
    unsafe fn set_unique(ret: *mut Global<Object>, this: *mut Self, key: *const i32, persistent: *mut Global<Object>) {
        GlobalValueMap::<PhantomStdMapTraits>::set_unique(ret, this, key, persistent)
    }
}

impl SetUnique for GlobalValueMap<DefaultGlobalMapTraits> {
    #[inline(always)]
    unsafe fn set_unique(ret: *mut Global<Object>, this: *mut Self, key: *const i32, persistent: *mut Global<Object>) {
        GlobalValueMap::<DefaultGlobalMapTraits>::set_unique(ret, this, key, persistent)
    }
}

/// *
/// A map that uses Global as value and std::map as the backing
/// implementation. Globals are held non-weak.
///
/// C++11 embedders don't need this class, as they can use
/// Global directly in std containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdGlobalValueMap {
    pub base: GlobalValueMap<DefaultGlobalMapTraits>,
}

impl StdGlobalValueMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GlobalValueMap::<DefaultGlobalMapTraits>::destroy::<
            { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
            rt::c_void,
            (),
        >(this as *mut GlobalValueMap<DefaultGlobalMapTraits>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        GlobalValueMap::<DefaultGlobalMapTraits>::construct(
            this as *mut GlobalValueMap<DefaultGlobalMapTraits>,
            isolate,
        );
    }
}

impl rt::Destroy for StdGlobalValueMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdGlobalValueMap) { StdGlobalValueMap::destroy(this) }
}
