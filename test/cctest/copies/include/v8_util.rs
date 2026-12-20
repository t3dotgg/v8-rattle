// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-util.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_util::{
    GlobalValueMap, PERSISTENT_CONTAINER_NOT_FOUND, PersistentContainerCallbackType, PersistentValueMapBase,
    StdMapTraits,
};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::map::{MapIteratorUsizeI32, MapIteratorUsizeString, MapUsizeI32, MapUsizeString, eq, ne};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeUsizeI32, TreeNodeUsizeString};
use crate::lib::utility::{make_pair, make_pair_string_ref, pair};
use crate::test_::cctest::copies::test_api::{PhantomStdMapTraits, WeakCallbackDataType};

impl StdMapTraits<i32, Object> {
    #[inline]
    pub unsafe fn size(impl_: *mut MapUsizeI32) -> usize { MapUsizeI32::size(impl_) }

    #[inline]
    pub unsafe fn key(it: MapIteratorUsizeI32) -> i32 { (*MapIteratorUsizeI32::arrow(&raw const it)).first }

    #[inline]
    pub unsafe fn set(impl_: *mut MapUsizeI32, key: i32, value: usize) -> usize {
        let res = MapUsizeI32::insert_pair(impl_, &mut make_pair::<i32, usize>(key, value));
        let mut old_value = PERSISTENT_CONTAINER_NOT_FOUND;
        if !res.second {
            old_value = (*MapIteratorUsizeI32::arrow(&raw const res.first)).second;
            (*MapIteratorUsizeI32::arrow(&raw const res.first)).second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn get(impl_: *mut MapUsizeI32, key: i32) -> usize {
        let it = MapUsizeI32::find_mut_4(impl_, &raw const key);
        if eq::<i32, usize, TreeNodeUsizeI32>(it, MapUsizeI32::end_mut(impl_)) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        (*MapIteratorUsizeI32::arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn remove(impl_: *mut MapUsizeI32, key: i32) -> usize {
        let it = MapUsizeI32::find_mut_4(impl_, &raw const key);
        if eq::<i32, usize, TreeNodeUsizeI32>(it, MapUsizeI32::end_mut(impl_)) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        let value = (*MapIteratorUsizeI32::arrow(&raw const it)).second;
        MapUsizeI32::erase_tree_iterator::<TreeNodeUsizeI32>(impl_, it);
        value
    }
}

impl StdMapTraits<string, Value> {
    #[inline]
    pub unsafe fn key(ret: *mut string, it: MapIteratorUsizeString) {
        *ret = string::new_copy(&raw const (*MapIteratorUsizeString::arrow(&raw const it)).first);
    }

    #[inline]
    pub unsafe fn set(impl_: *mut MapUsizeString, key: *mut string, mut value: usize) -> usize {
        let res: pair<MapIteratorUsizeString, bool> = {
            rt::temp!(t, pair<string, usize>);
            make_pair_string_ref::<usize>(t.p(), key, &raw mut value);
            MapUsizeString::insert_pair(impl_, t.live())
        };
        let mut old_value = PERSISTENT_CONTAINER_NOT_FOUND;
        if !res.second {
            old_value = (*MapIteratorUsizeString::arrow(&raw const res.first)).second;
            (*MapIteratorUsizeString::arrow(&raw const res.first)).second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn remove(impl_: *mut MapUsizeString, key: *mut string) -> usize {
        let it = MapUsizeString::find_mut_string(impl_, key);
        if eq::<string, usize, TreeNodeUsizeString>(it, MapUsizeString::end_mut(impl_)) {
            return PERSISTENT_CONTAINER_NOT_FOUND;
        }
        let value = (*MapIteratorUsizeString::arrow(&raw const it)).second;
        MapUsizeString::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(impl_, it);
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
        map: *mut PersistentValueMap,
        key: *const string,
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
    pub unsafe fn key_from_weak_callback_info(ret: *mut string, data: *const WeakCallbackInfo<(), rt::c_void>) {
        *ret = string::new();
    }

    #[inline]
    pub unsafe fn dispose_callback_data(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn dispose(isolate: *mut Isolate, value: *mut Global<Value>, key: *mut string) {}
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

impl PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits> {
    /// Return value for key and remove it from the map.
    #[inline]
    pub unsafe fn remove(ret: *mut Global<Value>, this: *mut Self, key: *const string) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, Global<Value>);
            Self::release::<{ DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 }, rt::c_void, ()>(
                t_2.p(),
                StdMapTraits::<string, Value>::remove(&raw mut (*this).impl_, {
                    *t.p() = string::new_copy(key);
                    t.live()
                }),
            );
            Global::<Value>::pass(ret, t_2.live());
        }
    }

    /// Traverses the map repeatedly,
    /// in case side effects of disposal cause insertions.
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits::<string, Value>::empty(&raw mut (*this).impl_) {
            rt::object!(impl_ = MapUsizeString::construct());
            StdMapTraits::<string, Value>::swap(&raw mut (*this).impl_, impl_);
            let mut i = StdMapTraits::<string, Value>::begin(impl_);
            while ne::<string, usize, TreeNodeUsizeString>(i, StdMapTraits::<string, Value>::end(impl_)) {
                {
                    rt::temp!(t, Global<Value>);
                    rt::temp!(t_2, Global<Value>);
                    rt::temp!(t_3, string);
                    DefaultPersistentValueMapTraits::dispose(
                        (*this).isolate,
                        {
                            Global::<Value>::pass(t_2.p(), {
                                Self::release::<
                                    { DefaultPersistentValueMapTraits::CALLBACK_TYPE as u32 },
                                    rt::c_void,
                                    (),
                                >(t.p(), StdMapTraits::<string, Value>::value(i));
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            StdMapTraits::<string, Value>::key(t_3.p(), i);
                            t_3.live()
                        },
                    );
                }
                MapIteratorUsizeString::inc(&raw mut i);
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        MapUsizeString::destroy_3(&raw mut (*this).impl_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMap {
    pub base: PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
}

impl PersistentValueMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::destroy(
            this as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::construct(
            this as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
            isolate,
        );
    }

    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn set(ret: *mut Global<Value>, this: *mut Self, key: *const string, value: Local<Value>) {
        rt::scoped!(
            Global<Value>,
            persistent = Global::<Value>::with_isolate(
                PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::isolate(
                    this as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>
                ),
                value
            )
        );
        Self::set_unique(ret, this, key, &raw mut persistent);
    }

    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn set_unique(
        ret: *mut Global<Value>,
        this: *mut Self,
        key: *const string,
        persistent: *mut Global<Value>,
    ) {
        if matches!(DefaultPersistentValueMapTraits::CALLBACK_TYPE, PersistentContainerCallbackType::NotWeak) {
            PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::annotate_strong_retainer(
                this as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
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
                PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::isolate(
                    this as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
                ),
                persistent as *const PersistentBase<Value>,
            );
            PersistentBase::<Value>::set_weak_with_parameter_void(
                persistent as *mut PersistentBase<Value>,
                DefaultPersistentValueMapTraits::weak_callback_parameter(this, key, value),
                Some(Self::weak_callback),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<string, Value>::set(
            PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::impl_(
                this as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
            ),
            &mut rt::scoped(string::new_copy(key)).0,
            PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::clear_and_leak(persistent),
        );
        {
            rt::temp!(t, Global<Value>);
            PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::release::<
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
            let mut key = rt::room!(string);
            DefaultPersistentValueMapTraits::key_from_weak_callback_info(&raw mut key, data);
            let _key = rt::guard(&raw mut key);
            {
                rt::temp!(t, Global<Value>);
                rt::temp!(t_2, Global<Value>);
                rt::temp!(t_3, string);
                DefaultPersistentValueMapTraits::dispose(
                    WeakCallbackInfo::<(), rt::c_void>::get_isolate(data),
                    {
                        Global::<Value>::pass(t_2.p(), {
                            PersistentValueMapBase::<string, Value, DefaultPersistentValueMapTraits>::remove(
                                t.p(),
                                persistent_value_map
                                    as *mut PersistentValueMapBase<string, Value, DefaultPersistentValueMapTraits>,
                                &raw const key,
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        *t_3.p() = string::new_copy(&raw const key);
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

impl GlobalValueMap<PhantomStdMapTraits> {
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
            PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::annotate_strong_retainer(
                this as *mut PersistentValueMapBase<i32, Object, PhantomStdMapTraits>,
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
                PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::isolate(
                    this as *mut PersistentValueMapBase<i32, Object, PhantomStdMapTraits>,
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
            PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::impl_(
                this as *mut PersistentValueMapBase<i32, Object, PhantomStdMapTraits>,
            ),
            *key,
            PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::clear_and_leak(persistent),
        );
        {
            rt::temp!(t, Global<Object>);
            PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::release::<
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
            PersistentValueMapBase::<i32, Object, PhantomStdMapTraits>::remove_weak(
                map as *mut PersistentValueMapBase<i32, Object, PhantomStdMapTraits>,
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
            PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::annotate_strong_retainer(
                this as *mut PersistentValueMapBase<i32, Object, DefaultGlobalMapTraits>,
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
                PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::isolate(
                    this as *mut PersistentValueMapBase<i32, Object, DefaultGlobalMapTraits>,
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
            PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::impl_(
                this as *mut PersistentValueMapBase<i32, Object, DefaultGlobalMapTraits>,
            ),
            *key,
            PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::clear_and_leak(persistent),
        );
        {
            rt::temp!(t, Global<Object>);
            PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::release::<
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
            PersistentValueMapBase::<i32, Object, DefaultGlobalMapTraits>::remove_weak(
                map as *mut PersistentValueMapBase<i32, Object, DefaultGlobalMapTraits>,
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
