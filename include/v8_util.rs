// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-util.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local_Object, Local_Value};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global_Object, Global_Value, PersistentBase_Object, PersistentBase_Value};
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_void, WeakCallbackType, weak_callback_type};
use crate::lib::map::map_string_usize;
use crate::lib::string::string;
use crate::src::copies::lib::map::{__map_iterator_4b37, op_ne___map_iterator_4b37_ref};
use crate::test_::cctest::copies::include::v8_weak_callback_info::WeakCallbackInfo_WeakCallbackDataType;
use crate::test_::cctest::copies::lib::__utility::pair::{
    make_pair_i32_ref_usize_ref, make_pair_string_ref_usize_ref, pair_7d89,
};
use crate::test_::cctest::copies::lib::map::{
    __map_iterator_f2ba, map_i32_usize, op_eq, op_eq___map_iterator_f2ba_ref, op_ne___map_iterator_f2ba_ref,
    swap_i32_usize_7521, swap_string_usize_7a92,
};
use crate::test_::cctest::test_api::PhantomStdMapTraits_i32_Object;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

pub const kPersistentContainerNotFound: usize = 0;

pub type PersistentContainerCallbackType = u32;
pub const kNotWeak: PersistentContainerCallbackType = 0;
pub const kWeakWithParameter: PersistentContainerCallbackType = 1;
pub const kWeakWithInternalFields: PersistentContainerCallbackType = 2;

// *
// A default trait implementation for PersistentValueMap which uses std::map
// as a backing map.
//
// Users will have to implement their own weak callbacks & dispose traits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdMapTraits_i32_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdMapTraits_string_Value {
    pub _empty: u8,
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Empty(impl_: *mut map_i32_usize) -> bool { map_i32_usize::empty(impl_) }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Empty(impl_: *mut map_string_usize) -> bool { map_string_usize::empty(impl_) }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Size(impl_: *mut map_i32_usize) -> usize { map_i32_usize::size(impl_) }

    #[inline]
    pub unsafe fn Swap(a: *mut map_i32_usize, b: *mut map_i32_usize) { swap_i32_usize_7521(a, b); }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Swap(a: *mut map_string_usize, b: *mut map_string_usize) { swap_string_usize_7a92(a, b); }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Begin(impl_: *mut map_i32_usize) -> __map_iterator_f2ba { map_i32_usize::begin(impl_) }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Begin(impl_: *mut map_string_usize) -> __map_iterator_4b37 { map_string_usize::begin(impl_) }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn End(impl_: *mut map_i32_usize) -> __map_iterator_f2ba { map_i32_usize::end(impl_) }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn End(impl_: *mut map_string_usize) -> __map_iterator_4b37 { map_string_usize::end(impl_) }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Key(it: __map_iterator_f2ba) -> i32 { (*__map_iterator_f2ba::op_arrow(&raw const it)).first }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Key(ret: *mut string, it: __map_iterator_4b37) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*__map_iterator_4b37::op_arrow(&raw const it)).first);
    }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Value(it: __map_iterator_f2ba) -> usize { (*__map_iterator_f2ba::op_arrow(&raw const it)).second }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Value(it: __map_iterator_4b37) -> usize { (*__map_iterator_4b37::op_arrow(&raw const it)).second }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Set(impl_: *mut map_i32_usize, key: i32, value: usize) -> usize {
        let res = map_i32_usize::insert_pair_i32_usize_0(impl_, &mut make_pair_i32_ref_usize_ref(key, value));
        let mut old_value: usize = kPersistentContainerNotFound;
        if !res.second {
            old_value = (*__map_iterator_f2ba::op_arrow(&raw const res.first)).second;
            (*__map_iterator_f2ba::op_arrow(&raw const res.first)).second = value;
        }
        old_value
    }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Set(impl_: *mut map_string_usize, key: *mut string, mut value: usize) -> usize {
        let res: pair_7d89 = {
            rt::temp!(t_1, pair_string_usize);
            make_pair_string_ref_usize_ref(t_1.p(), key, &raw mut value);
            map_string_usize::insert_pair_string_usize_0(impl_, t_1.live())
        };
        let mut old_value: usize = kPersistentContainerNotFound;
        if !res.second {
            old_value = (*__map_iterator_4b37::op_arrow(&raw const res.first)).second;
            (*__map_iterator_4b37::op_arrow(&raw const res.first)).second = value;
        }
        old_value
    }
}

impl StdMapTraits_i32_Object {
    #[inline]
    pub unsafe fn Get(impl_: *mut map_i32_usize, key: i32) -> usize {
        let it = map_i32_usize::find(impl_, &raw const key);
        if op_eq___map_iterator_f2ba_ref(it, map_i32_usize::end(impl_)) {
            return kPersistentContainerNotFound;
        }
        (*__map_iterator_f2ba::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn Remove(impl_: *mut map_i32_usize, key: i32) -> usize {
        let it = map_i32_usize::find(impl_, &raw const key);
        if op_eq___map_iterator_f2ba_ref(it, map_i32_usize::end(impl_)) {
            return kPersistentContainerNotFound;
        }
        let value = (*__map_iterator_f2ba::op_arrow(&raw const it)).second;
        map_i32_usize::erase(impl_, it);
        value
    }
}

impl StdMapTraits_string_Value {
    #[inline]
    pub unsafe fn Remove(impl_: *mut map_string_usize, key: *mut string) -> usize {
        let it = map_string_usize::find(impl_, key);
        if op_eq(it, map_string_usize::end(impl_)) {
            return kPersistentContainerNotFound;
        }
        let value = (*__map_iterator_4b37::op_arrow(&raw const it)).second;
        map_string_usize::erase(impl_, it);
        value
    }
}

// *
// A default trait implementation for PersistentValueMap, which inherits
// a std:map backing map from StdMapTraits and holds non-weak persistent
// objects and has no special Dispose handling.
//
// You should not derive from this class, since MapType depends on the
// surrounding class, and hence a subclass cannot simply inherit the methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPersistentValueMapTraits_string_Value {
    pub _empty: u8,
}

impl DefaultPersistentValueMapTraits_string_Value {
    // Weak callback & friends:
    pub const kCallbackType: PersistentContainerCallbackType = kNotWeak;

    #[inline]
    pub unsafe fn WeakCallbackParameter(
        map: *mut PersistentValueMap_string_Value_1e5d,
        key: *const string,
        value: Local_Value,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn MapFromWeakCallbackInfo(
        data: *const WeakCallbackInfo_void,
    ) -> *mut PersistentValueMap_string_Value_1e5d {
        std::ptr::null_mut::<PersistentValueMap_string_Value_1e5d>()
    }

    #[inline]
    pub unsafe fn KeyFromWeakCallbackInfo(ret: *mut string, data: *const WeakCallbackInfo_void) { string::ctor(ret); }

    #[inline]
    pub unsafe fn DisposeCallbackData(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn Dispose(isolate: *mut Isolate, value: *mut Global_Value, key: *mut string) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalMapTraits_i32_Object {
    pub _empty: u8,
}

impl DefaultGlobalMapTraits_i32_Object {
    // Weak callback & friends:
    pub const kCallbackType: PersistentContainerCallbackType = kNotWeak;

    #[inline]
    pub unsafe fn WeakCallbackParameter(
        map: *mut GlobalValueMap_i32_Object_682a,
        key: *const i32,
        value: Local_Object,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn MapFromWeakCallbackInfo(data: *const WeakCallbackInfo_void) -> *mut GlobalValueMap_i32_Object_682a {
        std::ptr::null_mut::<GlobalValueMap_i32_Object_682a>()
    }

    #[inline]
    pub unsafe fn KeyFromWeakCallbackInfo(data: *const WeakCallbackInfo_void) -> i32 { 0 }

    #[inline]
    pub unsafe fn DisposeCallbackData(data: *mut rt::c_void) {}

    #[inline]
    pub unsafe fn Dispose(isolate: *mut Isolate, value: *mut Global_Object, key: i32) {}
}

// *
// A map wrapper that allows using Global as a mapped value.
// C++11 embedders don't need this class, as they can use Global
// directly in std containers.
//
// The map relies on a backing map, whose type and accessors are described
// by the Traits class. The backing map will handle values of type
// PersistentContainerValue, with all conversion into and out of V8
// handles being transparently handled by this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase_i32_Object_e257 {
    pub isolate_: *mut Isolate,
    pub impl_: map_i32_usize,
    pub label_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase_i32_Object_c852 {
    pub isolate_: *mut Isolate,
    pub impl_: map_i32_usize,
    pub label_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase_string_Value_59ce {
    pub isolate_: *mut Isolate,
    pub impl_: map_string_usize,
    pub label_: *const i8,
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Return size of the map.
    #[inline]
    pub unsafe fn Size(this: *mut Self) -> usize { StdMapTraits_i32_Object::Size(&raw mut (*this).impl_) }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn Size(this: *mut Self) -> usize { StdMapTraits_i32_Object::Size(&raw mut (*this).impl_) }
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Return whether the map holds weak persistents.
    #[inline]
    pub unsafe fn IsWeak(this: *mut Self) -> bool {
        PhantomStdMapTraits_i32_Object::kCallbackType as i32 != kNotWeak as i32
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn IsWeak(this: *mut Self) -> bool {
        DefaultGlobalMapTraits_i32_Object::kCallbackType as i32 != kNotWeak as i32
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Get value stored in map.
    #[inline]
    pub unsafe fn Get(this: *mut Self, key: i32) -> Local_Object {
        let p = Self::FromVal(StdMapTraits_i32_Object::Get(&raw mut (*this).impl_, key));
        Local_Object::New((*this).isolate_, p)
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn Get(this: *mut Self, key: i32) -> Local_Object {
        let p = Self::FromVal(StdMapTraits_i32_Object::Get(&raw mut (*this).impl_, key));
        Local_Object::New((*this).isolate_, p)
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Return value for key and remove it from the map.
    #[inline]
    pub unsafe fn Remove(ret: *mut Global_Object, this: *mut Self, key: i32) {
        {
            rt::temp!(t_1, Global_Object);
            Self::Release(t_1.p(), StdMapTraits_i32_Object::Remove(&raw mut (*this).impl_, key));
            Global_Object::Pass(ret, t_1.live());
        }
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn Remove(ret: *mut Global_Object, this: *mut Self, key: i32) {
        {
            rt::temp!(t_1, Global_Object);
            Self::Release(t_1.p(), StdMapTraits_i32_Object::Remove(&raw mut (*this).impl_, key));
            Global_Object::Pass(ret, t_1.live());
        }
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn Remove(ret: *mut Global_Value, this: *mut Self, key: *const string) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, Global_Value);
            Self::Release(
                t_1.p(),
                StdMapTraits_string_Value::Remove(&raw mut (*this).impl_, {
                    string::__Cr_ctor_string_ref_366d5(t_2.p(), key);
                    t_2.live()
                }),
            );
            Global_Value::Pass(ret, t_1.live());
        }
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Traverses the map repeatedly,
    // in case side effects of disposal cause insertions.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits_i32_Object::Empty(&raw mut (*this).impl_) {
            let mut impl_ = rt::room!(map_i32_usize);
            map_i32_usize::ctor(&raw mut impl_);
            let _impl = rt::guard(&raw mut impl_);
            StdMapTraits_i32_Object::Swap(&raw mut (*this).impl_, &raw mut impl_);
            let mut i = StdMapTraits_i32_Object::Begin(&raw mut impl_);
            while op_ne___map_iterator_f2ba_ref(i, StdMapTraits_i32_Object::End(&raw mut impl_)) {
                {
                    rt::temp!(t_2, Global_Object);
                    rt::temp!(t_1, Global_Object);
                    PhantomStdMapTraits_i32_Object::Dispose(
                        (*this).isolate_,
                        {
                            Global_Object::Pass(t_1.p(), {
                                Self::Release(t_2.p(), StdMapTraits_i32_Object::Value(i));
                                t_2.live()
                            });
                            t_1.live()
                        },
                        StdMapTraits_i32_Object::Key(i),
                    );
                }
                __map_iterator_f2ba::op_inc(&raw mut i);
            }
        }
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits_i32_Object::Empty(&raw mut (*this).impl_) {
            let mut impl_ = rt::room!(map_i32_usize);
            map_i32_usize::ctor(&raw mut impl_);
            let _impl = rt::guard(&raw mut impl_);
            StdMapTraits_i32_Object::Swap(&raw mut (*this).impl_, &raw mut impl_);
            let mut i = StdMapTraits_i32_Object::Begin(&raw mut impl_);
            while op_ne___map_iterator_f2ba_ref(i, StdMapTraits_i32_Object::End(&raw mut impl_)) {
                {
                    rt::temp!(t_2, Global_Object);
                    rt::temp!(t_1, Global_Object);
                    DefaultGlobalMapTraits_i32_Object::Dispose(
                        (*this).isolate_,
                        {
                            Global_Object::Pass(t_1.p(), {
                                Self::Release(t_2.p(), StdMapTraits_i32_Object::Value(i));
                                t_2.live()
                            });
                            t_1.live()
                        },
                        StdMapTraits_i32_Object::Key(i),
                    );
                }
                __map_iterator_f2ba::op_inc(&raw mut i);
            }
        }
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        // TODO(dcarney): figure out if this swap and loop is necessary.
        while !StdMapTraits_string_Value::Empty(&raw mut (*this).impl_) {
            let mut impl_ = rt::room!(map_string_usize);
            map_string_usize::__Cr_ctor_b1dd9(&raw mut impl_);
            let _impl = rt::guard(&raw mut impl_);
            StdMapTraits_string_Value::Swap(&raw mut (*this).impl_, &raw mut impl_);
            let mut i = StdMapTraits_string_Value::Begin(&raw mut impl_);
            while op_ne___map_iterator_4b37_ref(i, StdMapTraits_string_Value::End(&raw mut impl_)) {
                {
                    rt::temp!(t_2, Global_Value);
                    rt::temp!(t_1, Global_Value);
                    rt::temp!(t_3, string);
                    DefaultPersistentValueMapTraits_string_Value::Dispose(
                        (*this).isolate_,
                        {
                            Global_Value::Pass(t_1.p(), {
                                Self::Release(t_2.p(), StdMapTraits_string_Value::Value(i));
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
                __map_iterator_4b37::op_inc(&raw mut i);
            }
        }
    }
}

// *
// Helper class for GetReference/SetWithReference. Do not use outside
// that context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase_i32_Object_e257_PersistentValueReference {
    pub value_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentValueMapBase_i32_Object_c852_PersistentValueReference {
    pub value_: usize,
}

impl PersistentValueMapBase_i32_Object_e257_PersistentValueReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: kPersistentContainerNotFound } }
}

impl PersistentValueMapBase_i32_Object_c852_PersistentValueReference {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: kPersistentContainerNotFound } }
}

impl PersistentValueMapBase_i32_Object_e257_PersistentValueReference {
    #[inline]
    pub unsafe fn NewLocal(self, isolate: *mut Isolate) -> Local_Object {
        Local_Object::New(isolate, ValueHelper::SlotAsValue_Object_1_usize(self.value_ as *mut usize))
    }
}

impl PersistentValueMapBase_i32_Object_c852_PersistentValueReference {
    #[inline]
    pub unsafe fn NewLocal(self, isolate: *mut Isolate) -> Local_Object {
        Local_Object::New(isolate, ValueHelper::SlotAsValue_Object_1_usize(self.value_ as *mut usize))
    }
}

impl PersistentValueMapBase_i32_Object_e257_PersistentValueReference {
    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self { value_: value } }
}

impl PersistentValueMapBase_i32_Object_c852_PersistentValueReference {
    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self { value_: value } }
}

impl PersistentValueMapBase_i32_Object_e257_PersistentValueReference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: usize) { (*this).value_ = value; }
}

impl PersistentValueMapBase_i32_Object_c852_PersistentValueReference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: usize) { (*this).value_ = value; }
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Get a reference to a map value. This enables fast, repeated access
    // to a value stored in the map while the map remains unchanged.
    //
    // Careful: This is potentially unsafe, so please use with care.
    // The value will become invalid if the value for this key changes
    // in the underlying map, as a result of Set or Remove for the same
    // key; as a result of the weak callback for the same key; or as a
    // result of calling Clear() or destruction of the map.
    #[inline]
    pub unsafe fn GetReference(
        this: *mut Self,
        key: i32,
    ) -> PersistentValueMapBase_i32_Object_e257_PersistentValueReference {
        PersistentValueMapBase_i32_Object_e257_PersistentValueReference::new_usize(StdMapTraits_i32_Object::Get(
            &raw mut (*this).impl_,
            key,
        ))
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn GetReference(
        this: *mut Self,
        key: i32,
    ) -> PersistentValueMapBase_i32_Object_c852_PersistentValueReference {
        PersistentValueMapBase_i32_Object_c852_PersistentValueReference::new_usize(StdMapTraits_i32_Object::Get(
            &raw mut (*this).impl_,
            key,
        ))
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        map_i32_usize::ctor(&raw mut (*this).impl_);
        (*this).label_ = std::ptr::null::<i8>();
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        map_i32_usize::ctor(&raw mut (*this).impl_);
        (*this).label_ = std::ptr::null::<i8>();
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        map_string_usize::__Cr_ctor_b1dd9(&raw mut (*this).impl_);
        (*this).label_ = std::ptr::null::<i8>();
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::Clear(this);
        map_i32_usize::dtor(&raw mut (*this).impl_);
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::Clear(this);
        map_i32_usize::dtor(&raw mut (*this).impl_);
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::Clear(this);
        map_string_usize::__Cr_dtor_d3438(&raw mut (*this).impl_);
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut map_i32_usize { &raw mut (*this).impl_ }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut map_i32_usize { &raw mut (*this).impl_ }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut map_string_usize { &raw mut (*this).impl_ }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn FromVal(v: usize) -> *mut Object { ValueHelper::SlotAsValue_Object_1_usize(v as *mut usize) }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn FromVal(v: usize) -> *mut Object { ValueHelper::SlotAsValue_Object_1_usize(v as *mut usize) }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn ClearAndLeak(persistent: *mut Global_Object) -> usize {
        let address = *IndirectHandleBase::slot(&raw mut (*persistent).base.base);
        IndirectHandleBase::Clear(&raw mut (*persistent).base.base);
        address as usize
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn ClearAndLeak(persistent: *mut Global_Object) -> usize {
        let address = *IndirectHandleBase::slot(&raw mut (*persistent).base.base);
        IndirectHandleBase::Clear(&raw mut (*persistent).base.base);
        address as usize
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn ClearAndLeak(persistent: *mut Global_Value) -> usize {
        let address = *IndirectHandleBase::slot(&raw mut (*persistent).base.base);
        IndirectHandleBase::Clear(&raw mut (*persistent).base.base);
        address as usize
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn Leak(persistent: *mut Global_Object) -> usize {
        *IndirectHandleBase::slot(&raw mut (*persistent).base.base) as usize
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn Leak(persistent: *mut Global_Object) -> usize {
        *IndirectHandleBase::slot(&raw mut (*persistent).base.base) as usize
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    // *
    // Return a container value as Global and make sure the weak
    // callback is properly disposed of. All remove functionality should go
    // through this.
    #[inline]
    pub unsafe fn Release(ret: *mut Global_Object, v: usize) {
        let mut p = Global_Object::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) = v as *mut usize;
        if PhantomStdMapTraits_i32_Object::kCallbackType as i32 != kNotWeak as i32
            && PersistentBase_Object::IsWeak(&raw const p.base)
        {
            PhantomStdMapTraits_i32_Object::DisposeCallbackData(PersistentBase_Object::ClearWeak_WeakCallbackDataType(
                &raw mut p.base,
            ));
        }
        Global_Object::Pass(ret, &raw mut p);
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn Release(ret: *mut Global_Object, v: usize) {
        let mut p = Global_Object::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) = v as *mut usize;
        if DefaultGlobalMapTraits_i32_Object::kCallbackType as i32 != kNotWeak as i32
            && PersistentBase_Object::IsWeak(&raw const p.base)
        {
            DefaultGlobalMapTraits_i32_Object::DisposeCallbackData(PersistentBase_Object::ClearWeak_void(
                &raw mut p.base,
            ));
        }
        Global_Object::Pass(ret, &raw mut p);
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn Release(ret: *mut Global_Value, v: usize) {
        let mut p = Global_Value::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) = v as *mut usize;
        if DefaultPersistentValueMapTraits_string_Value::kCallbackType as i32 != kNotWeak as i32
            && PersistentBase_Value::IsWeak(&raw const p.base)
        {
            DefaultPersistentValueMapTraits_string_Value::DisposeCallbackData(PersistentBase_Value::ClearWeak_void(
                &raw mut p.base,
            ));
        }
        Global_Value::Pass(ret, &raw mut p);
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn RemoveWeak(this: *mut Self, key: *const i32) {
        let mut p = Global_Object::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) =
            StdMapTraits_i32_Object::Remove(&raw mut (*this).impl_, *key) as *mut usize;
        PersistentBase_Object::Reset(&raw mut p.base);
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn RemoveWeak(this: *mut Self, key: *const i32) {
        let mut p = Global_Object::new();
        let _p = rt::guard(&raw mut p);
        *IndirectHandleBase::slot(&raw mut p.base.base) =
            StdMapTraits_i32_Object::Remove(&raw mut (*this).impl_, *key) as *mut usize;
        PersistentBase_Object::Reset(&raw mut p.base);
    }
}

impl PersistentValueMapBase_i32_Object_e257 {
    #[inline]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, persistent: *mut Global_Object) {
        PersistentBase_Object::AnnotateStrongRetainer(persistent as *mut PersistentBase_Object, (*this).label_);
    }
}

impl PersistentValueMapBase_i32_Object_c852 {
    #[inline]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, persistent: *mut Global_Object) {
        PersistentBase_Object::AnnotateStrongRetainer(persistent as *mut PersistentBase_Object, (*this).label_);
    }
}

impl PersistentValueMapBase_string_Value_59ce {
    #[inline]
    pub unsafe fn AnnotateStrongRetainer(this: *mut Self, persistent: *mut Global_Value) {
        PersistentBase_Value::AnnotateStrongRetainer(persistent as *mut PersistentBase_Value, (*this).label_);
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
        PersistentValueMapBase_string_Value_59ce::dtor(this as *mut PersistentValueMapBase_string_Value_59ce);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase_string_Value_59ce::ctor(this as *mut PersistentValueMapBase_string_Value_59ce, isolate);
    }

    // *
    // Put value into map. Depending on Traits::kIsWeak, the value will be held
    // by the map strongly or weakly.
    // Returns old value as Global.
    #[inline]
    pub unsafe fn Set(ret: *mut Global_Value, this: *mut Self, key: *const string, value: Local_Value) {
        let mut persistent = Global_Value::new_Value(
            PersistentValueMapBase_string_Value_59ce::isolate(this as *mut PersistentValueMapBase_string_Value_59ce),
            value,
        );
        let _persistent = rt::guard(&raw mut persistent);
        Self::SetUnique(ret, this, key, &raw mut persistent);
    }

    // *
    // Put the value into the map, and set the 'weak' callback when demanded
    // by the Traits class.
    #[inline]
    pub unsafe fn SetUnique(
        ret: *mut Global_Value,
        this: *mut Self,
        key: *const string,
        persistent: *mut Global_Value,
    ) {
        if DefaultPersistentValueMapTraits_string_Value::kCallbackType as i32 == kNotWeak as i32 {
            PersistentValueMapBase_string_Value_59ce::AnnotateStrongRetainer(
                this as *mut PersistentValueMapBase_string_Value_59ce,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType = if DefaultPersistentValueMapTraits_string_Value::kCallbackType as i32
                == kWeakWithInternalFields as i32
            {
                weak_callback_type::kInternalFields
            } else {
                weak_callback_type::kParameter
            };
            let value = Local_Value::New_PersistentBase_Value_ref(
                PersistentValueMapBase_string_Value_59ce::isolate(
                    this as *mut PersistentValueMapBase_string_Value_59ce,
                ),
                persistent as *const PersistentBase_Value,
            );
            PersistentBase_Value::SetWeak_void(
                persistent as *mut PersistentBase_Value,
                DefaultPersistentValueMapTraits_string_Value::WeakCallbackParameter(this, key, value),
                Some(Self::WeakCallback),
                callback_type,
            );
        }
        let old_value: usize = {
            rt::temp!(t_1, string);
            StdMapTraits_string_Value::Set(
                PersistentValueMapBase_string_Value_59ce::impl_(this as *mut PersistentValueMapBase_string_Value_59ce),
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), key);
                    t_1.live()
                },
                PersistentValueMapBase_string_Value_59ce::ClearAndLeak(persistent),
            )
        };
        {
            rt::temp!(t_2, Global_Value);
            PersistentValueMapBase_string_Value_59ce::Release(t_2.p(), old_value);
            Global_Value::Pass(ret, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn WeakCallback(data: *const WeakCallbackInfo_void) {
        if DefaultPersistentValueMapTraits_string_Value::kCallbackType as i32 != kNotWeak as i32 {
            let persistentValueMap = DefaultPersistentValueMapTraits_string_Value::MapFromWeakCallbackInfo(data);
            let mut key = rt::room!(string);
            DefaultPersistentValueMapTraits_string_Value::KeyFromWeakCallbackInfo(&raw mut key, data);
            let _key = rt::guard(&raw mut key);
            {
                rt::temp!(t_2, Global_Value);
                rt::temp!(t_1, Global_Value);
                rt::temp!(t_3, string);
                DefaultPersistentValueMapTraits_string_Value::Dispose(
                    WeakCallbackInfo_void::GetIsolate(data),
                    {
                        Global_Value::Pass(t_1.p(), {
                            PersistentValueMapBase_string_Value_59ce::Remove(
                                t_2.p(),
                                persistentValueMap as *mut PersistentValueMapBase_string_Value_59ce,
                                &raw const key,
                            );
                            t_2.live()
                        });
                        t_1.live()
                    },
                    {
                        string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const key);
                        t_3.live()
                    },
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalValueMap_i32_Object_96e1 {
    pub base: PersistentValueMapBase_i32_Object_e257,
}

impl rt::Destroy for GlobalValueMap_i32_Object_96e1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalValueMap_i32_Object_96e1) { GlobalValueMap_i32_Object_96e1::dtor(this) }
}

impl GlobalValueMap_i32_Object_96e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentValueMapBase_i32_Object_e257::dtor(this as *mut PersistentValueMapBase_i32_Object_e257);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalValueMap_i32_Object_682a {
    pub base: PersistentValueMapBase_i32_Object_c852,
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentValueMapBase_i32_Object_c852::dtor(this as *mut PersistentValueMapBase_i32_Object_c852);
    }
}

impl GlobalValueMap_i32_Object_96e1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase_i32_Object_e257::ctor(this as *mut PersistentValueMapBase_i32_Object_e257, isolate);
    }
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        PersistentValueMapBase_i32_Object_c852::ctor(this as *mut PersistentValueMapBase_i32_Object_c852, isolate);
    }
}

impl GlobalValueMap_i32_Object_96e1 {
    // *
    // Put value into map. Depending on Traits::kIsWeak, the value will be held
    // by the map strongly or weakly.
    // Returns old value as Global.
    #[inline]
    pub unsafe fn Set(ret: *mut Global_Object, this: *mut Self, key: *const i32, value: Local_Object) {
        let mut persistent = Global_Object::new_Object(
            PersistentValueMapBase_i32_Object_e257::isolate(this as *mut PersistentValueMapBase_i32_Object_e257),
            value,
        );
        let _persistent = rt::guard(&raw mut persistent);
        Self::SetUnique(ret, this, key, &raw mut persistent);
    }
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn Set(ret: *mut Global_Object, this: *mut Self, key: *const i32, value: Local_Object) {
        let mut persistent = Global_Object::new_Object(
            PersistentValueMapBase_i32_Object_c852::isolate(this as *mut PersistentValueMapBase_i32_Object_c852),
            value,
        );
        let _persistent = rt::guard(&raw mut persistent);
        Self::SetUnique(ret, this, key, &raw mut persistent);
    }
}

impl GlobalValueMap_i32_Object_96e1 {
    // *
    // Put the value into the map, and set the 'weak' callback when demanded
    // by the Traits class.
    #[inline]
    pub unsafe fn SetUnique(ret: *mut Global_Object, this: *mut Self, key: *const i32, persistent: *mut Global_Object) {
        if PhantomStdMapTraits_i32_Object::kCallbackType as i32 == kNotWeak as i32 {
            PersistentValueMapBase_i32_Object_e257::AnnotateStrongRetainer(
                this as *mut PersistentValueMapBase_i32_Object_e257,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType =
                if PhantomStdMapTraits_i32_Object::kCallbackType as i32 == kWeakWithInternalFields as i32 {
                    weak_callback_type::kInternalFields
                } else {
                    weak_callback_type::kParameter
                };
            let value = Local_Object::New_PersistentBase_Object_ref(
                PersistentValueMapBase_i32_Object_e257::isolate(this as *mut PersistentValueMapBase_i32_Object_e257),
                persistent as *const PersistentBase_Object,
            );
            PersistentBase_Object::SetWeak_WeakCallbackDataType(
                persistent as *mut PersistentBase_Object,
                PhantomStdMapTraits_i32_Object::WeakCallbackParameter(this, key, value),
                Some(Self::OnWeakCallback),
                callback_type,
            );
        }
        let old_value = StdMapTraits_i32_Object::Set(
            PersistentValueMapBase_i32_Object_e257::impl_(this as *mut PersistentValueMapBase_i32_Object_e257),
            *key,
            PersistentValueMapBase_i32_Object_e257::ClearAndLeak(persistent),
        );
        {
            rt::temp!(t_1, Global_Object);
            PersistentValueMapBase_i32_Object_e257::Release(t_1.p(), old_value);
            Global_Object::Pass(ret, t_1.live());
        }
    }
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn SetUnique(ret: *mut Global_Object, this: *mut Self, key: *const i32, persistent: *mut Global_Object) {
        if DefaultGlobalMapTraits_i32_Object::kCallbackType as i32 == kNotWeak as i32 {
            PersistentValueMapBase_i32_Object_c852::AnnotateStrongRetainer(
                this as *mut PersistentValueMapBase_i32_Object_c852,
                persistent,
            );
        } else {
            let callback_type: WeakCallbackType =
                if DefaultGlobalMapTraits_i32_Object::kCallbackType as i32 == kWeakWithInternalFields as i32 {
                    weak_callback_type::kInternalFields
                } else {
                    weak_callback_type::kParameter
                };
            let value = Local_Object::New_PersistentBase_Object_ref(
                PersistentValueMapBase_i32_Object_c852::isolate(this as *mut PersistentValueMapBase_i32_Object_c852),
                persistent as *const PersistentBase_Object,
            );
            PersistentBase_Object::SetWeak_void(
                persistent as *mut PersistentBase_Object,
                DefaultGlobalMapTraits_i32_Object::WeakCallbackParameter(this, key, value),
                Some(Self::OnWeakCallback),
                callback_type,
            );
        }
        let old_value = StdMapTraits_i32_Object::Set(
            PersistentValueMapBase_i32_Object_c852::impl_(this as *mut PersistentValueMapBase_i32_Object_c852),
            *key,
            PersistentValueMapBase_i32_Object_c852::ClearAndLeak(persistent),
        );
        {
            rt::temp!(t_1, Global_Object);
            PersistentValueMapBase_i32_Object_c852::Release(t_1.p(), old_value);
            Global_Object::Pass(ret, t_1.live());
        }
    }
}

impl GlobalValueMap_i32_Object_96e1 {
    // *
    // Put a value into the map and update the reference.
    // Restrictions of GetReference apply here as well.
    #[inline]
    pub unsafe fn Set_Global_Object(
        ret: *mut Global_Object,
        this: *mut Self,
        key: *const i32,
        value: *mut Global_Object,
        reference: *mut PersistentValueMapBase_i32_Object_e257_PersistentValueReference,
    ) {
        PersistentValueMapBase_i32_Object_e257_PersistentValueReference::op_assign(
            reference,
            PersistentValueMapBase_i32_Object_e257::Leak(value),
        );
        Self::SetUnique(ret, this, key, value);
    }
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn Set_Global_Object(
        ret: *mut Global_Object,
        this: *mut Self,
        key: *const i32,
        value: *mut Global_Object,
        reference: *mut PersistentValueMapBase_i32_Object_c852_PersistentValueReference,
    ) {
        PersistentValueMapBase_i32_Object_c852_PersistentValueReference::op_assign(
            reference,
            PersistentValueMapBase_i32_Object_c852::Leak(value),
        );
        Self::SetUnique(ret, this, key, value);
    }
}

impl GlobalValueMap_i32_Object_96e1 {
    #[inline]
    pub unsafe fn OnWeakCallback(data: *const WeakCallbackInfo_WeakCallbackDataType) {
        if PhantomStdMapTraits_i32_Object::kCallbackType as i32 != kNotWeak as i32 {
            let map = PhantomStdMapTraits_i32_Object::MapFromWeakCallbackInfo(data);
            let key = PhantomStdMapTraits_i32_Object::KeyFromWeakCallbackInfo(data);
            PersistentValueMapBase_i32_Object_e257::RemoveWeak(
                map as *mut PersistentValueMapBase_i32_Object_e257,
                &raw const key,
            );
            WeakCallbackInfo_WeakCallbackDataType::SetSecondPassCallback(data, Some(Self::SecondWeakCallback));
        }
    }
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn OnWeakCallback(data: *const WeakCallbackInfo_void) {
        if DefaultGlobalMapTraits_i32_Object::kCallbackType as i32 != kNotWeak as i32 {
            let map = DefaultGlobalMapTraits_i32_Object::MapFromWeakCallbackInfo(data);
            let key = DefaultGlobalMapTraits_i32_Object::KeyFromWeakCallbackInfo(data);
            PersistentValueMapBase_i32_Object_c852::RemoveWeak(
                map as *mut PersistentValueMapBase_i32_Object_c852,
                &raw const key,
            );
            WeakCallbackInfo_void::SetSecondPassCallback(data, Some(Self::SecondWeakCallback));
        }
    }
}

impl GlobalValueMap_i32_Object_96e1 {
    #[inline]
    pub unsafe fn SecondWeakCallback(data: *const WeakCallbackInfo_WeakCallbackDataType) {
        PhantomStdMapTraits_i32_Object::DisposeWeak(data);
    }
}

impl GlobalValueMap_i32_Object_682a {
    #[inline]
    pub unsafe fn SecondWeakCallback(data: *const WeakCallbackInfo_void) {}
}

// *
// A map that uses Global as value and std::map as the backing
// implementation. Globals are held non-weak.
//
// C++11 embedders don't need this class, as they can use
// Global directly in std containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdGlobalValueMap_i32_Object {
    pub base: GlobalValueMap_i32_Object_682a,
}

impl rt::Destroy for StdGlobalValueMap_i32_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdGlobalValueMap_i32_Object) { StdGlobalValueMap_i32_Object::dtor(this) }
}

impl StdGlobalValueMap_i32_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GlobalValueMap_i32_Object_682a::dtor(this as *mut GlobalValueMap_i32_Object_682a);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        GlobalValueMap_i32_Object_682a::ctor(this as *mut GlobalValueMap_i32_Object_682a, isolate);
    }
}
