// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-util.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_util::{
    GlobalValueMap, PERSISTENT_CONTAINER_NOT_FOUND, PersistentContainerCallbackType, PersistentValueMapBase,
    StdMapTraits,
};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::map::{MapIteratorUsizeI32, MapIteratorUsizeString, MapUsizeI32, MapUsizeString, eq, ne};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeUsizeI32;
use crate::lib::utility::{make_pair, make_pair_2, pair};
use crate::test_::cctest::copies::test_api::{PhantomStdMapTraits, WeakCallbackDataType};
use rt::{Place as _, Ptr, Text as _};

impl StdMapTraits<i32, Object> {
    #[inline]
    pub unsafe fn size(impl_: Ptr<MapUsizeI32>) -> usize { impl_.size() }

    #[inline]
    pub unsafe fn key(it: MapIteratorUsizeI32) -> i32 { it.arrow().first }

    #[inline]
    pub unsafe fn set(impl_: Ptr<MapUsizeI32>, key: i32, value: usize) -> usize {
        let res = impl_.insert_pair_pair::<TreeNodeUsizeI32, allocator<TreeNodeUsizeI32>>(Ptr::to(&mut make_pair::<
            Ptr<i32>,
            Ptr<usize>,
            _,
            _,
            i32,
            usize,
        >(
            key, value
        )));
        let mut old_value = PERSISTENT_CONTAINER_NOT_FOUND;
        if !res.second {
            old_value = res.first.arrow().second;
            res.first.arrow().m().second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn get(impl_: Ptr<MapUsizeI32>, key: i32) -> usize {
        let it = impl_.find_mut(key.p());
        if eq(it, impl_.end_mut()) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        it.arrow().second
    }

    #[inline]
    pub unsafe fn remove(impl_: Ptr<MapUsizeI32>, key: i32) -> usize {
        let it = impl_.find_mut(key.p());
        if eq(it, impl_.end_mut()) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        let value = it.arrow().second;
        impl_.erase_tree_iterator_2(it);
        value
    }
}

impl StdMapTraits<string, Value> {
    #[inline]
    pub unsafe fn key(ret: Ptr<string>, it: MapIteratorUsizeString) {
        *ret.m() = string::new_copy(it.arrow().first.p());
    }

    #[inline]
    pub unsafe fn set(impl_: Ptr<MapUsizeString>, key: Ptr<string>, mut value: usize) -> usize {
        let res: pair<MapIteratorUsizeString, bool> = {
            rt::object!(pair<string, usize>, t = make_pair_2::<Ptr<string>, Ptr<usize>, string, usize, Ptr<string>>(key, value.p()));
            impl_.insert_pair(t)
        };
        let mut old_value = PERSISTENT_CONTAINER_NOT_FOUND;
        if !res.second {
            old_value = res.first.arrow().second;
            res.first.arrow().m().second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn remove(impl_: Ptr<MapUsizeString>, key: Ptr<string>) -> usize {
        let it = impl_.find_mut(key);
        if eq(it, impl_.end_mut()) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        let value = it.arrow().second;
        impl_.erase_tree_iterator(it);
        value
    }
}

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
        map: Ptr<PersistentValueMap>,
        key: Ptr<string>,
        value: Local<Value>,
    ) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn map_from_weak_callback_info(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) -> Ptr<PersistentValueMap> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn key_from_weak_callback_info(ret: Ptr<string>, data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
        *ret.m() = string::new();
    }

    #[inline]
    pub unsafe fn dispose_callback_data(data: Ptr<rt::c_void>) {}

    #[inline]
    pub unsafe fn dispose(isolate: Ptr<Isolate>, value: Ptr<Global<Value>>, key: Ptr<string>) {}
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
        map: Ptr<GlobalValueMap<Self>>,
        key: Ptr<i32>,
        value: Local<Object>,
    ) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn map_from_weak_callback_info(
        data: Ptr<WeakCallbackInfo<(), rt::c_void>>,
    ) -> Ptr<GlobalValueMap<Self>> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn key_from_weak_callback_info(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) -> i32 { 0 }

    #[inline]
    pub unsafe fn dispose_callback_data(data: Ptr<rt::c_void>) {}

    #[inline]
    pub unsafe fn dispose(isolate: Ptr<Isolate>, value: Ptr<Global<Object>>, key: i32) {}
}

impl PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits> {
    /// Return value for key and remove it from the map.
    #[inline]
    pub unsafe fn remove(&self, ret: Ptr<Global<Value>>, key: Ptr<string>) {
        rt::scoped!(string, t = string::new_copy(key));
        rt::object!(
            Global<Value>,
            t_2 = Self::release::<{ DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, ()>(
                StdMapTraits::<string, Value>::remove(self.impl_.p(), t.p())
            )
        );
        t_2.pass(ret);
    }

    /// Traverses the map repeatedly,
    /// in case side effects of disposal cause insertions.
    #[inline]
    pub unsafe fn clear(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits::<string, Value>::empty(self.impl_.p()) {
            rt::object!(impl_ = MapUsizeString::construct());
            StdMapTraits::<string, Value>::swap(self.impl_.p(), impl_);
            let i = StdMapTraits::<string, Value>::begin(impl_);
            while ne(i, StdMapTraits::<string, Value>::end(impl_)) {
                {
                    let isolate = self.isolate;
                    rt::object!(
                        Global<Value>,
                        t = Self::release::<{ DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, ()>(
                            StdMapTraits::<string, Value>::value(i)
                        )
                    );
                    rt::object!(Global<Value>, t_2 = t.pass());
                    rt::object!(string, t_3 = StdMapTraits::<string, Value>::key(i));
                    DefaultPersistentValueMapTraits::dispose(isolate, t_2, t_3);
                }
                i.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.clear();
        self.impl_.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMap {
    pub base: PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
}

rt::derives!(PersistentValueMap, base: PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>);

impl PersistentValueMap {
    #[inline]
    pub unsafe fn destroy(&self) {
        PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::construct(self, isolate);
    }

    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn set(&self, ret: Ptr<Global<Value>>, key: Ptr<string>, value: Local<Value>) {
        rt::scoped!(Global<Value>, persistent = Global::with_isolate(self.isolate(), value));
        self.set_unique(ret, key, persistent.p());
    }

    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn set_unique(&self, ret: Ptr<Global<Value>>, key: Ptr<string>, persistent: Ptr<Global<Value>>) {
        if matches!(DefaultPersistentValueMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            self.annotate_strong_retainer(persistent);
        } else {
            let callback_type: WeakCallbackType = if matches!(
                DefaultPersistentValueMapTraits::CALLBACK_TYPE,
                PersistentContainerCallbackType::WeakWithInternalFields
            ) {
                WeakCallbackType::InternalFields
            } else {
                WeakCallbackType::Parameter
            };
            let value = Local::<Value>::make_persistent_base(self.isolate(), persistent.cast());
            persistent.set_weak_with_parameter_void(
                DefaultPersistentValueMapTraits::weak_callback_parameter(self.p(), key, value),
                Some(Self::weak_callback_plain),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<string, Value>::set(
            self.impl_(),
            Ptr::to(&mut rt::scoped(string::new_copy(key)).0),
            PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::clear_and_leak(persistent),
        );
        rt::object!(
            Global<Value>,
            t = PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::release::<
                { DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 },
                rt::c_void,
                (),
            >(old_value)
        );
        t.pass(ret);
    }

    #[inline]
    pub unsafe fn weak_callback(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
        if !matches!(DefaultPersistentValueMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            let persistent_value_map = DefaultPersistentValueMapTraits::map_from_weak_callback_info(data);
            rt::object!(string, mut key = DefaultPersistentValueMapTraits::key_from_weak_callback_info(data));
            let a = data.get_isolate();
            rt::object!(Global<Value>, t = persistent_value_map.remove(key.p()));
            rt::object!(Global<Value>, t_2 = t.pass());
            rt::scoped!(string, t_3 = string::new_copy(key.p()));
            DefaultPersistentValueMapTraits::dispose(a, t_2, t_3.p());
        }
    }

    pub unsafe fn weak_callback_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) { Self::weak_callback(Ptr::new(p0)) }
}

impl rt::Destroy for PersistentValueMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentValueMap) { PersistentValueMap::destroy(&*this) }
}

impl GlobalValueMap<PhantomStdMapTraits> {
    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn set_unique(&self, ret: Ptr<Global<Object>>, key: Ptr<i32>, persistent: Ptr<Global<Object>>) {
        if matches!(PhantomStdMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            self.annotate_strong_retainer(persistent);
        } else {
            let callback_type: WeakCallbackType = if matches!(
                PhantomStdMapTraits::CALLBACK_TYPE,
                PersistentContainerCallbackType::WeakWithInternalFields
            ) {
                WeakCallbackType::InternalFields
            } else {
                WeakCallbackType::Parameter
            };
            let value = Local::<Object>::make_persistent_base(self.isolate(), persistent.cast());
            persistent.set_weak_with_parameter::<WeakCallbackDataType>(
                PhantomStdMapTraits::weak_callback_parameter(self.p(), key, value),
                Some(Self::on_weak_callback_plain),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<i32, Object>::set(
            self.impl_(),
            *key,
            PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::clear_and_leak(persistent),
        );
        rt::object!(
            Global<Object>,
            t = PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::release::<
                { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
                WeakCallbackDataType,
                WeakCallbackDataType,
            >(old_value)
        );
        t.pass(ret);
    }

    #[inline]
    pub unsafe fn on_weak_callback(data: Ptr<WeakCallbackInfo<WeakCallbackDataType>>) {
        if !matches!(PhantomStdMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            let map = PhantomStdMapTraits::map_from_weak_callback_info(data);
            let key = PhantomStdMapTraits::key_from_weak_callback_info(data);
            map.remove_weak(key.p());
            data.set_second_pass_callback(Some(Self::second_weak_callback_plain));
        }
    }

    pub unsafe fn on_weak_callback_plain(p0: *const WeakCallbackInfo<WeakCallbackDataType>) {
        Self::on_weak_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn second_weak_callback(data: Ptr<WeakCallbackInfo<WeakCallbackDataType>>) {
        PhantomStdMapTraits::dispose_weak(data);
    }

    pub unsafe fn second_weak_callback_plain(p0: *const WeakCallbackInfo<WeakCallbackDataType>) {
        Self::second_weak_callback(Ptr::new(p0))
    }
}

impl GlobalValueMap<DefaultGlobalMapTraits> {
    #[inline]
    pub unsafe fn set_unique(&self, ret: Ptr<Global<Object>>, key: Ptr<i32>, persistent: Ptr<Global<Object>>) {
        if matches!(DefaultGlobalMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            self.annotate_strong_retainer(persistent);
        } else {
            let callback_type: WeakCallbackType = if matches!(
                DefaultGlobalMapTraits::CALLBACK_TYPE,
                PersistentContainerCallbackType::WeakWithInternalFields
            ) {
                WeakCallbackType::InternalFields
            } else {
                WeakCallbackType::Parameter
            };
            let value = Local::<Object>::make_persistent_base(self.isolate(), persistent.cast());
            persistent.set_weak_with_parameter_void(
                DefaultGlobalMapTraits::weak_callback_parameter(self.p(), key, value),
                Some(Self::on_weak_callback_plain),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<i32, Object>::set(
            self.impl_(),
            *key,
            PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::clear_and_leak(persistent),
        );
        rt::object!(
            Global<Object>,
            t = PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::release::<
                { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
                rt::c_void,
                (),
            >(old_value)
        );
        t.pass(ret);
    }

    #[inline]
    pub unsafe fn on_weak_callback(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
        if !matches!(DefaultGlobalMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            let map = DefaultGlobalMapTraits::map_from_weak_callback_info(data);
            let key = DefaultGlobalMapTraits::key_from_weak_callback_info(data);
            map.remove_weak(key.p());
            data.set_second_pass_callback(Some(Self::second_weak_callback_plain));
        }
    }

    pub unsafe fn on_weak_callback_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
        Self::on_weak_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn second_weak_callback(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {}

    pub unsafe fn second_weak_callback_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
        Self::second_weak_callback(Ptr::new(p0))
    }
}

impl rt::Destroy for GlobalValueMap<PhantomStdMapTraits> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalValueMap<PhantomStdMapTraits>) {
        GlobalValueMap::<PhantomStdMapTraits>::destroy::<
            { PhantomStdMapTraits::CALLBACK_TYPE as u32 },
            WeakCallbackDataType,
            WeakCallbackDataType,
        >(&*this)
    }
}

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

rt::derives!(StdGlobalValueMap, base: GlobalValueMap<DefaultGlobalMapTraits>);

impl StdGlobalValueMap {
    #[inline]
    pub unsafe fn destroy(&self) {
        GlobalValueMap::<DefaultGlobalMapTraits>::destroy::<
            { DefaultGlobalMapTraits::CALLBACK_TYPE as u32 },
            rt::c_void,
            (),
        >(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        GlobalValueMap::<DefaultGlobalMapTraits>::construct(self, isolate);
    }
}

impl rt::Destroy for StdGlobalValueMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdGlobalValueMap) { StdGlobalValueMap::destroy(&*this) }
}
