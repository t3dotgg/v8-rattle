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
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType, weak_callback_type};
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_iterator, __tree_iterator_846b, __tree_iterator_a890,
    __tree_node___value_type_i32_usize_void_ptr,
};
use crate::lib::__utility::pair::{
    __Cr_make_pair_T_T_525_9be21, make_pair_string_ref_T_525, pair, pair_7d89, pair_const_string_usize,
};
use crate::lib::map::{
    __Cr_map_a2b55, __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_i32_usize, map_string_usize,
    swap_1695,
};
use crate::lib::string::basic_string;
use crate::opaque::{__value_type, __value_type_string_usize};
use crate::test_::cctest::test_api::{PhantomStdMapTraits_i32_Object, PhantomStdMapTraits_i32_Object_WeakCallbackDataType};

pub const kPersistentContainerNotFound: usize = 0;

pub type PersistentContainerCallbackType = u32;
pub const kNotWeak: PersistentContainerCallbackType = 0;
/// These correspond to v8::WeakCallbackType
pub const kWeakWithParameter: PersistentContainerCallbackType = 1;
pub const kWeakWithInternalFields: PersistentContainerCallbackType = 2;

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

pub type StdMapTraits_string_Value = StdMapTraits<basic_string<i8>, Value>;

impl<K: Copy, V: Copy> StdMapTraits<K, V> {
    #[inline]
    pub unsafe fn Empty(impl_: *mut __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>) -> bool {
        __Cr_map_a2b55::<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>::empty(impl_)
    }

    #[inline]
    pub unsafe fn Swap(
        a: *mut __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>,
        b: *mut __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>,
    ) {
        swap_1695::<K>(a, b);
    }

    #[inline]
    pub unsafe fn Begin(
        impl_: *mut __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<K, usize>, *mut __Cr___tree_node_c55ed<__value_type<K, usize>, pair<K, usize>>>,
    > {
        __Cr_map_a2b55::<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>::begin::<
            __Cr___tree_node_c55ed<__value_type<K, usize>, pair<K, usize>>,
        >(impl_)
    }

    #[inline]
    pub unsafe fn End(
        impl_: *mut __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>,
    ) -> __map_iterator<
        __tree_iterator<__value_type<K, usize>, *mut __Cr___tree_node_c55ed<__value_type<K, usize>, pair<K, usize>>>,
    > {
        __Cr_map_a2b55::<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>::end::<
            __Cr___tree_node_c55ed<__value_type<K, usize>, pair<K, usize>>,
        >(impl_)
    }

    #[inline]
    pub unsafe fn Value(
        it: __map_iterator<
            __tree_iterator<
                __value_type<K, usize>,
                *mut __Cr___tree_node_c55ed<__value_type<K, usize>, pair<K, usize>>,
            >,
        >,
    ) -> usize {
        (*__map_iterator::<
            __tree_iterator<
                __value_type<K, usize>,
                *mut __Cr___tree_node_c55ed<__value_type<K, usize>, pair<K, usize>>,
            >,
        >::__Cr_op_arrow_const_f7497(&raw const it))
        .second
    }
}

impl StdMapTraits<i32, Object> {
    #[inline]
    pub unsafe fn Size(impl_: *mut map_i32_usize) -> usize { map_i32_usize::size(impl_) }

    #[inline]
    pub unsafe fn Key___map_iterator_f2ba(it: __map_iterator<__tree_iterator_a890>) -> i32 {
        (*__map_iterator::<__tree_iterator_a890>::__Cr_op_arrow_const_f7497(&raw const it)).first
    }

    #[inline]
    pub unsafe fn Set(impl_: *mut map_i32_usize, key: i32, value: usize) -> usize {
        let res =
            map_i32_usize::insert_pair_i32_usize_0(impl_, &mut __Cr_make_pair_T_T_525_9be21::<i32, usize>(key, value));
        let mut old_value = kPersistentContainerNotFound;
        if !res.second {
            old_value =
                (*__map_iterator::<__tree_iterator_a890>::__Cr_op_arrow_const_f7497(&raw const res.first)).second;
            (*__map_iterator::<__tree_iterator_a890>::__Cr_op_arrow_const_f7497(&raw const res.first)).second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn Get(impl_: *mut map_i32_usize, key: i32) -> usize {
        let it = map_i32_usize::__Cr_find_i32_ref_4a357(impl_, &raw const key);
        if __Cr_op_eq_T_T_414b9::<i32, usize, __tree_node___value_type_i32_usize_void_ptr>(
            it,
            map_i32_usize::end::<__tree_node___value_type_i32_usize_void_ptr>(impl_),
        ) {
            return kPersistentContainerNotFound;
        }
        (*__map_iterator::<__tree_iterator_a890>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn Remove(impl_: *mut map_i32_usize, key: i32) -> usize {
        let it = map_i32_usize::__Cr_find_i32_ref_4a357(impl_, &raw const key);
        if __Cr_op_eq_T_T_414b9::<i32, usize, __tree_node___value_type_i32_usize_void_ptr>(
            it,
            map_i32_usize::end::<__tree_node___value_type_i32_usize_void_ptr>(impl_),
        ) {
            return kPersistentContainerNotFound;
        }
        let value = (*__map_iterator::<__tree_iterator_a890>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        map_i32_usize::__Cr_erase_T_e90f1::<__tree_node___value_type_i32_usize_void_ptr>(impl_, it);
        value
    }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Key(ret: *mut basic_string<i8>, it: __map_iterator<__tree_iterator_846b>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            &raw const (*__map_iterator::<__tree_iterator_846b>::__Cr_op_arrow_const_f7497(&raw const it)).first,
        );
    }

    #[inline]
    pub unsafe fn Set_map_string_usize_ptr(
        impl_: *mut map_string_usize,
        key: *mut basic_string<i8>,
        mut value: usize,
    ) -> usize {
        let res: pair_7d89 = {
            rt::temp!(t_1, pair_const_string_usize);
            make_pair_string_ref_T_525::<usize>(t_1.p(), key, &raw mut value);
            map_string_usize::__Cr_insert_T_1195_a394b(impl_, t_1.live())
        };
        let mut old_value = kPersistentContainerNotFound;
        if !res.second {
            old_value =
                (*__map_iterator::<__tree_iterator_846b>::__Cr_op_arrow_const_f7497(&raw const res.first)).second;
            (*__map_iterator::<__tree_iterator_846b>::__Cr_op_arrow_const_f7497(&raw const res.first)).second = value;
        }
        old_value
    }

    #[inline]
    pub unsafe fn Remove_map_string_usize_ptr(impl_: *mut map_string_usize, key: *mut basic_string<i8>) -> usize {
        let it = map_string_usize::__Cr_find_string_ref_ad113(impl_, key);
        if __Cr_op_eq_T_T_414b9::<
            basic_string<i8>,
            usize,
            __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
        >(
            it,
            map_string_usize::end::<__Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>>(impl_),
        ) {
            return kPersistentContainerNotFound;
        }
        let value = (*__map_iterator::<__tree_iterator_846b>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        map_string_usize::__Cr_erase_T_91645(impl_, it);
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
pub struct DefaultPersistentValueMapTraits_string_Value {
    pub _empty: u8,
}

impl DefaultPersistentValueMapTraits_string_Value {
    /// Weak callback & friends:
    pub const kCallbackType: PersistentContainerCallbackType = kNotWeak;

    #[inline]
    pub unsafe fn WeakCallbackParameter(
        map: *mut PersistentValueMap_string_Value_1e5d,
        key: *const basic_string<i8>,
        value: Local<Value>,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn MapFromWeakCallbackInfo(
        data: *const WeakCallbackInfo<(), rt::c_void>,
    ) -> *mut PersistentValueMap_string_Value_1e5d {
        std::ptr::null_mut::<PersistentValueMap_string_Value_1e5d>()
    }

    #[inline]
    pub unsafe fn KeyFromWeakCallbackInfo(ret: *mut basic_string<i8>, data: *const WeakCallbackInfo<(), rt::c_void>) {
        <basic_string<i8>>::ctor(ret);
    }

    #[inline]
    pub unsafe fn DisposeCallbackData(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn Dispose(isolate: *mut Isolate, value: *mut Global<Value>, key: *mut basic_string<i8>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalMapTraits_i32_Object {
    pub _empty: u8,
}

impl DefaultGlobalMapTraits_i32_Object {
    /// Weak callback & friends:
    pub const kCallbackType: PersistentContainerCallbackType = kNotWeak;

    #[inline]
    pub unsafe fn WeakCallbackParameter(
        map: *mut GlobalValueMap<Self>,
        key: *const i32,
        value: Local<Object>,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn MapFromWeakCallbackInfo(data: *const WeakCallbackInfo<(), rt::c_void>) -> *mut GlobalValueMap<Self> {
        std::ptr::null_mut::<GlobalValueMap<Self>>()
    }

    #[inline]
    pub unsafe fn KeyFromWeakCallbackInfo(data: *const WeakCallbackInfo<(), rt::c_void>) -> i32 { 0 }

    #[inline]
    pub unsafe fn DisposeCallbackData(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn Dispose(isolate: *mut Isolate, value: *mut Global<Object>, key: i32) {}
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
    pub isolate_: *mut Isolate,
    pub impl_: __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>,
    pub label_: *const i8,
    pub _of: std::marker::PhantomData<(K, V, Traits)>,
}

pub type PersistentValueMapBase_i32_Object_e257 = PersistentValueMapBase<i32, Object, PhantomStdMapTraits_i32_Object>;

pub type PersistentValueMapBase_i32_Object_c852 =
    PersistentValueMapBase<i32, Object, DefaultGlobalMapTraits_i32_Object>;

pub type PersistentValueMapBase_string_Value_59ce =
    PersistentValueMapBase<basic_string<i8>, Value, DefaultPersistentValueMapTraits_string_Value>;

impl<Traits: Copy> PersistentValueMapBase<i32, Object, Traits> {
    /// *
    /// Return size of the map.
    #[inline]
    pub unsafe fn Size(this: *mut Self) -> usize { StdMapTraits::<i32, Object>::Size(&raw mut (*this).impl_) }

    /// *
    /// Return whether the map holds weak persistents.
    #[inline]
    pub unsafe fn IsWeak<const N: u32>(this: *mut Self) -> bool { N != kNotWeak }

    /// *
    /// Get value stored in map.
    #[inline]
    pub unsafe fn Get(this: *mut Self, key: i32) -> Local<Object> {
        let p = Self::FromVal(StdMapTraits::<i32, Object>::Get(&raw mut (*this).impl_, key));
        Local::<Object>::v8_New_Isolate_ptr_T_59e63((*this).isolate_, p)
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
    pub unsafe fn GetReference(this: *mut Self, key: i32) -> PersistentValueMapBase_PersistentValueReference<Traits> {
        PersistentValueMapBase_PersistentValueReference::<Traits>::new_usize(StdMapTraits::<i32, Object>::Get(
            &raw mut (*this).impl_,
            key,
        ))
    }

    #[inline]
    pub unsafe fn FromVal(v: usize) -> *mut Object { ValueHelper::SlotAsValue::<Object>(v as *mut usize) }

    #[inline]
    pub unsafe fn Leak(persistent: *mut Global<Object>) -> usize {
        *IndirectHandleBase::slot(&raw mut (*persistent).base.base) as usize
    }

    #[inline]
    pub unsafe fn RemoveWeak(this: *mut Self, key: *const i32) {
        let mut p = Global::<Object>::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) =
            StdMapTraits::<i32, Object>::Remove(&raw mut (*this).impl_, *key) as *mut usize;
        PersistentBase::<Object>::Reset(&raw mut p.base);
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    /// *
    /// Return value for key and remove it from the map.
    #[inline]
    pub unsafe fn v8_Remove_i32_ref_3ce14(ret: *mut Global<Object>, this: *mut Self, key: i32) {
        {
            rt::temp!(t_1, Global<Object>);
            Self::v8_Release_usize_fda42(t_1.p(), StdMapTraits::<i32, Object>::Remove(&raw mut (*this).impl_, key));
            Global::<Object>::Pass(ret, t_1.live());
        }
    }

    /// *
    /// Traverses the map repeatedly,
    /// in case side effects of disposal cause insertions.
    #[inline]
    pub unsafe fn v8_Clear_7d24d(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits::<i32, Object>::Empty(&raw mut (*this).impl_) {
            rt::local!(impl_, map_i32_usize);
            map_i32_usize::ctor(impl_);
            let _impl = rt::guard(impl_);
            StdMapTraits::<i32, Object>::Swap(&raw mut (*this).impl_, impl_);
            let mut i = StdMapTraits::<i32, Object>::Begin(impl_);
            while __Cr_op_ne_T_T_c0603::<i32, usize, __tree_node___value_type_i32_usize_void_ptr>(
                i,
                StdMapTraits::<i32, Object>::End(impl_),
            ) {
                {
                    rt::temp!(t_2, Global<Object>);
                    rt::temp!(t_1, Global<Object>);
                    PhantomStdMapTraits_i32_Object::Dispose(
                        (*this).isolate_,
                        {
                            Global::<Object>::Pass(t_1.p(), {
                                Self::v8_Release_usize_fda42(t_2.p(), StdMapTraits::<i32, Object>::Value(i));
                                t_2.live()
                            });
                            t_1.live()
                        },
                        StdMapTraits::<i32, Object>::Key___map_iterator_f2ba(i),
                    );
                }
                __map_iterator::<__tree_iterator_a890>::op_inc(&raw mut i);
            }
        }
    }

    #[inline]
    pub unsafe fn v8_dtor_c9f0f(this: *mut Self) {
        Self::v8_Clear_7d24d(this);
        map_i32_usize::__Cr_dtor_d75ed(&raw mut (*this).impl_);
    }

    /// *
    /// Return a container value as Global and make sure the weak
    /// callback is properly disposed of. All remove functionality should go
    /// through this.
    #[inline]
    pub unsafe fn v8_Release_usize_fda42(ret: *mut Global<Object>, v: usize) {
        let mut p = Global::<Object>::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) = v as *mut usize;
        if PhantomStdMapTraits_i32_Object::kCallbackType != kNotWeak
            && PersistentBase::<Object>::IsWeak(&raw const p.base)
        {
            PhantomStdMapTraits_i32_Object::DisposeCallbackData(
                PersistentBase::<Object>::ClearWeak_WeakCallbackDataType(&raw mut p.base),
            );
        }
        Global::<Object>::Pass(ret, &raw mut p);
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn v8_Remove_i32_ref_5f8be(ret: *mut Global<Object>, this: *mut Self, key: i32) {
        {
            rt::temp!(t_1, Global<Object>);
            Self::v8_Release_usize_16ca0(t_1.p(), StdMapTraits::<i32, Object>::Remove(&raw mut (*this).impl_, key));
            Global::<Object>::Pass(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn v8_Clear_a3943(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits::<i32, Object>::Empty(&raw mut (*this).impl_) {
            rt::local!(impl_, map_i32_usize);
            map_i32_usize::ctor(impl_);
            let _impl = rt::guard(impl_);
            StdMapTraits::<i32, Object>::Swap(&raw mut (*this).impl_, impl_);
            let mut i = StdMapTraits::<i32, Object>::Begin(impl_);
            while __Cr_op_ne_T_T_c0603::<i32, usize, __tree_node___value_type_i32_usize_void_ptr>(
                i,
                StdMapTraits::<i32, Object>::End(impl_),
            ) {
                {
                    rt::temp!(t_2, Global<Object>);
                    rt::temp!(t_1, Global<Object>);
                    DefaultGlobalMapTraits_i32_Object::Dispose(
                        (*this).isolate_,
                        {
                            Global::<Object>::Pass(t_1.p(), {
                                Self::v8_Release_usize_16ca0(t_2.p(), StdMapTraits::<i32, Object>::Value(i));
                                t_2.live()
                            });
                            t_1.live()
                        },
                        StdMapTraits::<i32, Object>::Key___map_iterator_f2ba(i),
                    );
                }
                __map_iterator::<__tree_iterator_a890>::op_inc(&raw mut i);
            }
        }
    }

    #[inline]
    pub unsafe fn v8_dtor_33d2e(this: *mut Self) {
        Self::v8_Clear_a3943(this);
        map_i32_usize::__Cr_dtor_d75ed(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn v8_Release_usize_16ca0(ret: *mut Global<Object>, v: usize) {
        let mut p = Global::<Object>::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) = v as *mut usize;
        if DefaultGlobalMapTraits_i32_Object::kCallbackType != kNotWeak
            && PersistentBase::<Object>::IsWeak(&raw const p.base)
        {
            DefaultGlobalMapTraits_i32_Object::DisposeCallbackData(PersistentBase::<Object>::ClearWeak(
                &raw mut p.base,
            ));
        }
        Global::<Object>::Pass(ret, &raw mut p);
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn Remove_string_ref(ret: *mut Global<Value>, this: *mut Self, key: *const basic_string<i8>) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, Global<Value>);
            Self::v8_Release_usize_17034(
                t_1.p(),
                StdMapTraits_string_Value::Remove_map_string_usize_ptr(&raw mut (*this).impl_, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), key);
                    t_2.live()
                }),
            );
            Global::<Value>::Pass(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn v8_Clear_94b26(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits_string_Value::Empty(&raw mut (*this).impl_) {
            rt::local!(impl_, map_string_usize);
            map_string_usize::ctor(impl_);
            let _impl = rt::guard(impl_);
            StdMapTraits_string_Value::Swap(&raw mut (*this).impl_, impl_);
            let mut i = StdMapTraits_string_Value::Begin(impl_);
            while __Cr_op_ne_T_T_c0603::<
                basic_string<i8>,
                usize,
                __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
            >(i, StdMapTraits_string_Value::End(impl_))
            {
                {
                    rt::temp!(t_2, Global<Value>);
                    rt::temp!(t_1, Global<Value>);
                    rt::temp!(t_3, basic_string<i8>);
                    DefaultPersistentValueMapTraits_string_Value::Dispose(
                        (*this).isolate_,
                        {
                            Global::<Value>::Pass(t_1.p(), {
                                Self::v8_Release_usize_17034(t_2.p(), StdMapTraits_string_Value::Value(i));
                                t_2.live()
                            });
                            t_1.live()
                        },
                        {
                            StdMapTraits_string_Value::Key(t_3.p(), i);
                            t_3.live()
                        },
                    );
                }
                __map_iterator::<__tree_iterator_846b>::op_inc(&raw mut i);
            }
        }
    }

    #[inline]
    pub unsafe fn v8_dtor_20a3f(this: *mut Self) {
        Self::v8_Clear_94b26(this);
        map_string_usize::__Cr_dtor_10063(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn v8_Release_usize_17034(ret: *mut Global<Value>, v: usize) {
        let mut p = Global::<Value>::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) = v as *mut usize;
        if DefaultPersistentValueMapTraits_string_Value::kCallbackType != kNotWeak
            && PersistentBase::<Value>::IsWeak(&raw const p.base)
        {
            DefaultPersistentValueMapTraits_string_Value::DisposeCallbackData(PersistentBase::<Value>::ClearWeak(
                &raw mut p.base,
            ));
        }
        Global::<Value>::Pass(ret, &raw mut p);
    }
}

/// *
/// Helper class for GetReference/SetWithReference. Do not use outside
/// that context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase_PersistentValueReference<Traits> {
    pub value_: usize,
    pub _of: std::marker::PhantomData<Traits>,
}

impl<Traits: Copy> PersistentValueMapBase_PersistentValueReference<Traits> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: kPersistentContainerNotFound, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn NewLocal(self, isolate: *mut Isolate) -> Local<Object> {
        Local::<Object>::v8_New_Isolate_ptr_T_59e63(
            isolate,
            ValueHelper::SlotAsValue::<Object>(self.value_ as *mut usize),
        )
    }

    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self { value_: value, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: usize) { (*this).value_ = value; }
}

impl<K: Copy, V: Copy, Traits: Copy> PersistentValueMapBase<K, V, Traits> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        __Cr_map_a2b55::<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>>::ctor(&raw mut (*this).impl_);
        (*this).label_ = std::ptr::null::<i8>();
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn impl_(
        this: *mut Self,
    ) -> *mut __Cr_map_a2b55<K, usize, __Cr_less_755af<K>, allocator<pair<K, usize>>> {
        &raw mut (*this).impl_
    }

    #[inline]
    pub unsafe fn ClearAndLeak(persistent: *mut Global<V>) -> usize {
        let address = *IndirectHandleBase::slot(&raw mut (*persistent).base.base);
        IndirectHandleBase::Clear(&raw mut (*persistent).base.base);
        address as usize
    }

    #[inline]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, persistent: *mut Global<V>) {
        PersistentBase::<V>::AnnotateStrongRetainer(persistent as *mut PersistentBase<V>, (*this).label_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMap_string_Value_1e5d {
    pub base: PersistentValueMapBase_string_Value_59ce,
}

impl rt::Destroy for PersistentValueMap_string_Value_1e5d {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentValueMap_string_Value_1e5d) {
        PersistentValueMap_string_Value_1e5d::dtor(this)
    }
}

impl PersistentValueMap_string_Value_1e5d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentValueMapBase_string_Value_59ce::v8_dtor_20a3f(this as *mut PersistentValueMapBase_string_Value_59ce);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase_string_Value_59ce::ctor(this as *mut PersistentValueMapBase_string_Value_59ce, isolate);
    }

    /// *
    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn Set(ret: *mut Global<Value>, this: *mut Self, key: *const basic_string<i8>, value: Local<Value>) {
        let mut persistent = Global::<Value>::new_Isolate_ptr_T_367(
            PersistentValueMapBase_string_Value_59ce::isolate(this as *mut PersistentValueMapBase_string_Value_59ce),
            value,
        );
        let _persistent = rt::guard(&raw mut persistent);
        Self::SetUnique(ret, this, key, &raw mut persistent);
    }

    /// *
    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn SetUnique(
        ret: *mut Global<Value>,
        this: *mut Self,
        key: *const basic_string<i8>,
        persistent: *mut Global<Value>,
    ) {
        if DefaultPersistentValueMapTraits_string_Value::kCallbackType == kNotWeak {
            PersistentValueMapBase_string_Value_59ce::AnnotateStrongRetainer(
                this as *mut PersistentValueMapBase_string_Value_59ce,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType =
                if DefaultPersistentValueMapTraits_string_Value::kCallbackType == kWeakWithInternalFields {
                    weak_callback_type::kInternalFields
                } else {
                    weak_callback_type::kParameter
                };
            let value = Local::<Value>::v8_New_Isolate_ptr_T_4951b(
                PersistentValueMapBase_string_Value_59ce::isolate(
                    this as *mut PersistentValueMapBase_string_Value_59ce,
                ),
                persistent as *const PersistentBase<Value>,
            );
            PersistentBase::<Value>::SetWeak_void_ptr(
                persistent as *mut PersistentBase<Value>,
                DefaultPersistentValueMapTraits_string_Value::WeakCallbackParameter(this, key, value),
                Some(Self::WeakCallback),
                callback_type,
            );
        }
        let old_value: usize = {
            rt::temp!(t_1, basic_string<i8>);
            StdMapTraits_string_Value::Set_map_string_usize_ptr(
                PersistentValueMapBase_string_Value_59ce::impl_(this as *mut PersistentValueMapBase_string_Value_59ce),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), key);
                    t_1.live()
                },
                PersistentValueMapBase_string_Value_59ce::ClearAndLeak(persistent),
            )
        };
        {
            rt::temp!(t_2, Global<Value>);
            PersistentValueMapBase_string_Value_59ce::v8_Release_usize_17034(t_2.p(), old_value);
            Global::<Value>::Pass(ret, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn WeakCallback(data: *const WeakCallbackInfo<(), rt::c_void>) {
        if DefaultPersistentValueMapTraits_string_Value::kCallbackType != kNotWeak {
            let persistentValueMap = DefaultPersistentValueMapTraits_string_Value::MapFromWeakCallbackInfo(data);
            let mut key = rt::room!(basic_string<i8>);
            DefaultPersistentValueMapTraits_string_Value::KeyFromWeakCallbackInfo(&raw mut key, data);
            let _key = rt::guard(&raw mut key);
            {
                rt::temp!(t_2, Global<Value>);
                rt::temp!(t_1, Global<Value>);
                rt::temp!(t_3, basic_string<i8>);
                DefaultPersistentValueMapTraits_string_Value::Dispose(
                    WeakCallbackInfo::<(), rt::c_void>::GetIsolate(data),
                    {
                        Global::<Value>::Pass(t_1.p(), {
                            PersistentValueMapBase_string_Value_59ce::Remove_string_ref(
                                t_2.p(),
                                persistentValueMap as *mut PersistentValueMapBase_string_Value_59ce,
                                &raw const key,
                            );
                            t_2.live()
                        });
                        t_1.live()
                    },
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const key);
                        t_3.live()
                    },
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalValueMap<Traits> {
    pub base: PersistentValueMapBase<i32, Object, Traits>,
    pub _of: std::marker::PhantomData<Traits>,
}

impl rt::Destroy for GlobalValueMap<PhantomStdMapTraits_i32_Object> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalValueMap<PhantomStdMapTraits_i32_Object>) {
        GlobalValueMap::<PhantomStdMapTraits_i32_Object>::v8_dtor_e2bf0(this)
    }
}

impl GlobalValueMap<PhantomStdMapTraits_i32_Object> {
    #[inline]
    pub unsafe fn v8_dtor_e2bf0(this: *mut Self) {
        PersistentValueMapBase_i32_Object_e257::v8_dtor_c9f0f(this as *mut PersistentValueMapBase_i32_Object_e257);
    }

    /// *
    /// Put value into map. Depending on Traits::kIsWeak, the value will be held
    /// by the map strongly or weakly.
    /// Returns old value as Global.
    #[inline]
    pub unsafe fn v8_Set_i32_ref_Local_Object_cdfd9(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        value: Local<Object>,
    ) {
        let mut persistent = Global::<Object>::new_Isolate_ptr_T_367(
            PersistentValueMapBase_i32_Object_e257::isolate(this as *mut PersistentValueMapBase_i32_Object_e257),
            value,
        );
        let _persistent = rt::guard(&raw mut persistent);
        Self::v8_SetUnique_i32_ref_Global_Object_ptr_7fd02(ret, this, key, &raw mut persistent);
    }

    /// *
    /// Put the value into the map, and set the 'weak' callback when demanded
    /// by the Traits class.
    #[inline]
    pub unsafe fn v8_SetUnique_i32_ref_Global_Object_ptr_7fd02(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        persistent: *mut Global<Object>,
    ) {
        if PhantomStdMapTraits_i32_Object::kCallbackType == kNotWeak {
            PersistentValueMapBase_i32_Object_e257::AnnotateStrongRetainer(
                this as *mut PersistentValueMapBase_i32_Object_e257,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType =
                if PhantomStdMapTraits_i32_Object::kCallbackType == kWeakWithInternalFields {
                    weak_callback_type::kInternalFields
                } else {
                    weak_callback_type::kParameter
                };
            let value = Local::<Object>::v8_New_Isolate_ptr_T_4951b(
                PersistentValueMapBase_i32_Object_e257::isolate(this as *mut PersistentValueMapBase_i32_Object_e257),
                persistent as *const PersistentBase<Object>,
            );
            PersistentBase::<Object>::SetWeak_T::<PhantomStdMapTraits_i32_Object_WeakCallbackDataType>(
                persistent as *mut PersistentBase<Object>,
                PhantomStdMapTraits_i32_Object::WeakCallbackParameter(this, key, value),
                Some(Self::OnWeakCallback_WeakCallbackInfo_WeakCallbackDataType_ref),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<i32, Object>::Set(
            PersistentValueMapBase_i32_Object_e257::impl_(this as *mut PersistentValueMapBase_i32_Object_e257),
            *key,
            PersistentValueMapBase_i32_Object_e257::ClearAndLeak(persistent),
        );
        {
            rt::temp!(t_1, Global<Object>);
            PersistentValueMapBase_i32_Object_e257::v8_Release_usize_fda42(t_1.p(), old_value);
            Global::<Object>::Pass(ret, t_1.live());
        }
    }

    /// *
    /// Put a value into the map and update the reference.
    /// Restrictions of GetReference apply here as well.
    #[inline]
    pub unsafe fn v8_Set_i32_ref_Global_Object_PersistentValueReference__5c74b(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        value: *mut Global<Object>,
        reference: *mut PersistentValueMapBase_PersistentValueReference<PhantomStdMapTraits_i32_Object>,
    ) {
        PersistentValueMapBase_PersistentValueReference::<PhantomStdMapTraits_i32_Object>::op_assign(
            reference,
            PersistentValueMapBase_i32_Object_e257::Leak(value),
        );
        Self::v8_SetUnique_i32_ref_Global_Object_ptr_7fd02(ret, this, key, value);
    }

    #[inline]
    pub unsafe fn OnWeakCallback_WeakCallbackInfo_WeakCallbackDataType_ref(
        data: *const WeakCallbackInfo<PhantomStdMapTraits_i32_Object_WeakCallbackDataType>,
    ) {
        if PhantomStdMapTraits_i32_Object::kCallbackType != kNotWeak {
            let map = PhantomStdMapTraits_i32_Object::MapFromWeakCallbackInfo(data);
            let key = PhantomStdMapTraits_i32_Object::KeyFromWeakCallbackInfo(data);
            PersistentValueMapBase_i32_Object_e257::RemoveWeak(
                map as *mut PersistentValueMapBase_i32_Object_e257,
                &raw const key,
            );
            <WeakCallbackInfo<PhantomStdMapTraits_i32_Object_WeakCallbackDataType>>::SetSecondPassCallback(
                data,
                Some(Self::SecondWeakCallback_WeakCallbackInfo_WeakCallbackDataType_ref),
            );
        }
    }

    #[inline]
    pub unsafe fn SecondWeakCallback_WeakCallbackInfo_WeakCallbackDataType_ref(
        data: *const WeakCallbackInfo<PhantomStdMapTraits_i32_Object_WeakCallbackDataType>,
    ) {
        PhantomStdMapTraits_i32_Object::DisposeWeak(data);
    }
}

impl GlobalValueMap<DefaultGlobalMapTraits_i32_Object> {
    #[inline]
    pub unsafe fn v8_dtor_d0403(this: *mut Self) {
        PersistentValueMapBase_i32_Object_c852::v8_dtor_33d2e(this as *mut PersistentValueMapBase_i32_Object_c852);
    }

    #[inline]
    pub unsafe fn v8_Set_i32_ref_Local_Object_97693(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        value: Local<Object>,
    ) {
        let mut persistent = Global::<Object>::new_Isolate_ptr_T_367(
            PersistentValueMapBase_i32_Object_c852::isolate(this as *mut PersistentValueMapBase_i32_Object_c852),
            value,
        );
        let _persistent = rt::guard(&raw mut persistent);
        Self::v8_SetUnique_i32_ref_Global_Object_ptr_872d6(ret, this, key, &raw mut persistent);
    }

    #[inline]
    pub unsafe fn v8_SetUnique_i32_ref_Global_Object_ptr_872d6(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        persistent: *mut Global<Object>,
    ) {
        if DefaultGlobalMapTraits_i32_Object::kCallbackType == kNotWeak {
            PersistentValueMapBase_i32_Object_c852::AnnotateStrongRetainer(
                this as *mut PersistentValueMapBase_i32_Object_c852,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType =
                if DefaultGlobalMapTraits_i32_Object::kCallbackType == kWeakWithInternalFields {
                    weak_callback_type::kInternalFields
                } else {
                    weak_callback_type::kParameter
                };
            let value = Local::<Object>::v8_New_Isolate_ptr_T_4951b(
                PersistentValueMapBase_i32_Object_c852::isolate(this as *mut PersistentValueMapBase_i32_Object_c852),
                persistent as *const PersistentBase<Object>,
            );
            PersistentBase::<Object>::SetWeak_void_ptr(
                persistent as *mut PersistentBase<Object>,
                DefaultGlobalMapTraits_i32_Object::WeakCallbackParameter(this, key, value),
                Some(Self::OnWeakCallback),
                callback_type,
            );
        }
        let old_value = StdMapTraits::<i32, Object>::Set(
            PersistentValueMapBase_i32_Object_c852::impl_(this as *mut PersistentValueMapBase_i32_Object_c852),
            *key,
            PersistentValueMapBase_i32_Object_c852::ClearAndLeak(persistent),
        );
        {
            rt::temp!(t_1, Global<Object>);
            PersistentValueMapBase_i32_Object_c852::v8_Release_usize_16ca0(t_1.p(), old_value);
            Global::<Object>::Pass(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn v8_Set_i32_ref_Global_Object_PersistentValueReference__cfbd8(
        ret: *mut Global<Object>,
        this: *mut Self,
        key: *const i32,
        value: *mut Global<Object>,
        reference: *mut PersistentValueMapBase_PersistentValueReference<DefaultGlobalMapTraits_i32_Object>,
    ) {
        PersistentValueMapBase_PersistentValueReference::<DefaultGlobalMapTraits_i32_Object>::op_assign(
            reference,
            PersistentValueMapBase_i32_Object_c852::Leak(value),
        );
        Self::v8_SetUnique_i32_ref_Global_Object_ptr_872d6(ret, this, key, value);
    }

    #[inline]
    pub unsafe fn OnWeakCallback(data: *const WeakCallbackInfo<(), rt::c_void>) {
        if DefaultGlobalMapTraits_i32_Object::kCallbackType != kNotWeak {
            let map = DefaultGlobalMapTraits_i32_Object::MapFromWeakCallbackInfo(data);
            let key = DefaultGlobalMapTraits_i32_Object::KeyFromWeakCallbackInfo(data);
            PersistentValueMapBase_i32_Object_c852::RemoveWeak(
                map as *mut PersistentValueMapBase_i32_Object_c852,
                &raw const key,
            );
            WeakCallbackInfo::<(), rt::c_void>::SetSecondPassCallback(data, Some(Self::SecondWeakCallback));
        }
    }

    #[inline]
    pub unsafe fn SecondWeakCallback(data: *const WeakCallbackInfo<(), rt::c_void>) {}
}

impl<Traits: Copy> GlobalValueMap<Traits> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase::<i32, Object, Traits>::ctor(
            this as *mut PersistentValueMapBase<i32, Object, Traits>,
            isolate,
        );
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
pub struct StdGlobalValueMap_i32_Object {
    pub base: GlobalValueMap<DefaultGlobalMapTraits_i32_Object>,
}

impl rt::Destroy for StdGlobalValueMap_i32_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdGlobalValueMap_i32_Object) { StdGlobalValueMap_i32_Object::dtor(this) }
}

impl StdGlobalValueMap_i32_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GlobalValueMap::<DefaultGlobalMapTraits_i32_Object>::v8_dtor_d0403(
            this as *mut GlobalValueMap<DefaultGlobalMapTraits_i32_Object>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        GlobalValueMap::<DefaultGlobalMapTraits_i32_Object>::ctor(
            this as *mut GlobalValueMap<DefaultGlobalMapTraits_i32_Object>,
            isolate,
        );
    }
}
