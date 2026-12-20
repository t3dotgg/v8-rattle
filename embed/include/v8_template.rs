// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-template.h
// What libv8.so has in another form than include/v8_template.rs, or alone.

use super::*;

impl ConstructorBehavior {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Throw as i32 || number > Self::Allow as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyHandlerConfiguration {
    pub getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    pub setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub query: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    pub deleter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    pub definer:
        Option<unsafe extern "C" fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub descriptor: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    pub data: Local<Data>,
    pub flags: PropertyHandlerFlags,
}

impl NamedPropertyHandlerConfiguration {
    #[inline]
    pub unsafe fn with_definer_and_descriptor(
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<
            unsafe extern "C" fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        >,
        descriptor: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self { getter, setter, query, deleter, enumerator, definer, descriptor, data, flags }
    }

    #[inline]
    pub unsafe fn new(
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self { getter, setter, query, deleter, enumerator, definer: None, descriptor: None, data, flags }
    }

    #[inline]
    pub unsafe fn with_definer(
        getter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        deleter: Option<unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<
            unsafe extern "C" fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        >,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self { getter, setter, query: None, deleter, enumerator, definer, descriptor, data, flags }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedPropertyHandlerConfiguration {
    pub getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    pub setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub query: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    pub deleter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
    pub definer:
        Option<unsafe extern "C" fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub descriptor: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    pub index_of: Option<unsafe extern "C" fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32>,
    pub iterable_to_list: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Value>)>,
    pub data: Local<Data>,
    pub flags: PropertyHandlerFlags,
}

impl IndexedPropertyHandlerConfiguration {
    #[inline]
    pub unsafe fn with_definer_and_descriptor(
        getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<
            unsafe extern "C" fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        >,
        descriptor: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query,
            deleter,
            enumerator,
            definer,
            descriptor,
            index_of: None,
            iterable_to_list: None,
            data,
            flags,
        }
    }

    #[inline]
    pub unsafe fn new(
        getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query,
            deleter,
            enumerator,
            definer: None,
            descriptor: None,
            index_of: None,
            iterable_to_list: None,
            data,
            flags,
        }
    }

    #[inline]
    pub unsafe fn with_definer(
        getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        deleter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<
            unsafe extern "C" fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        >,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query: None,
            deleter,
            enumerator,
            definer,
            descriptor,
            index_of: None,
            iterable_to_list: None,
            data,
            flags,
        }
    }

    #[inline]
    pub unsafe fn with_definer_and_descriptor_and_index_of(
        getter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe extern "C" fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<
            unsafe extern "C" fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32,
        >,
        descriptor: Option<unsafe extern "C" fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        index_of: Option<unsafe extern "C" fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32>,
        iterable_to_list: Option<unsafe extern "C" fn(*const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query,
            deleter,
            enumerator,
            definer,
            descriptor,
            index_of,
            iterable_to_list,
            data,
            flags,
        }
    }
}
