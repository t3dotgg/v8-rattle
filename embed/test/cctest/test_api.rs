// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api.cc, test/cctest/test-api.h
// What libv8.so has in another form than test/cctest/test_api.rs, or alone.

use super::*;
use crate::include::v8_microtask_queue::MicrotaskQueueVtable;
use crate::include::v8_platform::VirtualAddressSpaceVtable;

pub unsafe extern "C" fn returns42_c(p0: *const FunctionCallbackInfo<Value>) { returns42(Ptr::new(p0)) }

pub unsafe extern "C" fn do_nothing_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    do_nothing_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut TestResource),
    pub delete: unsafe extern "C" fn(*mut TestResource),
    pub is_cacheable: unsafe extern "C" fn(*const TestResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut TestResource, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const TestResource) -> usize,
    pub estimate_shared_memory_usage: unsafe extern "C" fn(*const TestResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut TestResource),
    pub lock: unsafe extern "C" fn(*const TestResource),
    pub unlock: unsafe extern "C" fn(*const TestResource),
    pub data: unsafe extern "C" fn(*const TestResource) -> *const u16,
    pub length: unsafe extern "C" fn(*const TestResource) -> usize,
}

unsafe extern "C" fn test_resource_vtable_destroy(p0: *mut TestResource) { (*p0).destroy() }

unsafe extern "C" fn test_resource_vtable_delete(p0: *mut TestResource) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn test_resource_vtable_is_cacheable(p0: *const TestResource) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn test_resource_vtable_unaccount(p0: *mut TestResource, p1: *mut Isolate) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn test_resource_vtable_estimate_memory_usage(p0: *const TestResource) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn test_resource_vtable_estimate_shared_memory_usage(
    p0: *const TestResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn test_resource_vtable_dispose(p0: *mut TestResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).dispose()
}

unsafe extern "C" fn test_resource_vtable_lock(p0: *const TestResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn test_resource_vtable_unlock(p0: *const TestResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn test_resource_vtable_data(p0: *const TestResource) -> *const u16 { (*p0).data().raw() }

unsafe extern "C" fn test_resource_vtable_length(p0: *const TestResource) -> usize { (*p0).length() }

pub static TEST_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestResourceVtable {
        destroy: test_resource_vtable_destroy,
        delete: test_resource_vtable_delete,
        is_cacheable: test_resource_vtable_is_cacheable,
        unaccount: test_resource_vtable_unaccount,
        estimate_memory_usage: test_resource_vtable_estimate_memory_usage,
        estimate_shared_memory_usage: test_resource_vtable_estimate_shared_memory_usage,
        dispose: test_resource_vtable_dispose,
        lock: test_resource_vtable_lock,
        unlock: test_resource_vtable_unlock,
        data: test_resource_vtable_data,
        length: test_resource_vtable_length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut TestOneByteResource),
    pub delete: unsafe extern "C" fn(*mut TestOneByteResource),
    pub is_cacheable: unsafe extern "C" fn(*const TestOneByteResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut TestOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const TestOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe extern "C" fn(*const TestOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut TestOneByteResource),
    pub lock: unsafe extern "C" fn(*const TestOneByteResource),
    pub unlock: unsafe extern "C" fn(*const TestOneByteResource),
    pub data: unsafe extern "C" fn(*const TestOneByteResource) -> *const i8,
    pub length: unsafe extern "C" fn(*const TestOneByteResource) -> usize,
}

unsafe extern "C" fn test_one_byte_resource_vtable_destroy(p0: *mut TestOneByteResource) { (*p0).destroy() }

unsafe extern "C" fn test_one_byte_resource_vtable_delete(p0: *mut TestOneByteResource) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn test_one_byte_resource_vtable_is_cacheable(p0: *const TestOneByteResource) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn test_one_byte_resource_vtable_unaccount(p0: *mut TestOneByteResource, p1: *mut Isolate) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn test_one_byte_resource_vtable_estimate_memory_usage(p0: *const TestOneByteResource) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn test_one_byte_resource_vtable_estimate_shared_memory_usage(
    p0: *const TestOneByteResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn test_one_byte_resource_vtable_dispose(p0: *mut TestOneByteResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).dispose()
}

unsafe extern "C" fn test_one_byte_resource_vtable_lock(p0: *const TestOneByteResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn test_one_byte_resource_vtable_unlock(p0: *const TestOneByteResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn test_one_byte_resource_vtable_data(p0: *const TestOneByteResource) -> *const i8 {
    (*p0).data().raw()
}

unsafe extern "C" fn test_one_byte_resource_vtable_length(p0: *const TestOneByteResource) -> usize { (*p0).length() }

pub static TEST_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestOneByteResourceVtable {
            destroy: test_one_byte_resource_vtable_destroy,
            delete: test_one_byte_resource_vtable_delete,
            is_cacheable: test_one_byte_resource_vtable_is_cacheable,
            unaccount: test_one_byte_resource_vtable_unaccount,
            estimate_memory_usage: test_one_byte_resource_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: test_one_byte_resource_vtable_estimate_shared_memory_usage,
            dispose: test_one_byte_resource_vtable_dispose,
            lock: test_one_byte_resource_vtable_lock,
            unlock: test_one_byte_resource_vtable_unlock,
            data: test_one_byte_resource_vtable_data,
            length: test_one_byte_resource_vtable_length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomLengthResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut RandomLengthResource),
    pub delete: unsafe extern "C" fn(*mut RandomLengthResource),
    pub is_cacheable: unsafe extern "C" fn(*const RandomLengthResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut RandomLengthResource, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const RandomLengthResource) -> usize,
    pub estimate_shared_memory_usage: unsafe extern "C" fn(*const RandomLengthResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut RandomLengthResource),
    pub lock: unsafe extern "C" fn(*const RandomLengthResource),
    pub unlock: unsafe extern "C" fn(*const RandomLengthResource),
    pub data: unsafe extern "C" fn(*const RandomLengthResource) -> *const u16,
    pub length: unsafe extern "C" fn(*const RandomLengthResource) -> usize,
}

unsafe extern "C" fn random_length_resource_vtable_destroy(p0: *mut RandomLengthResource) { (*p0).destroy() }

unsafe extern "C" fn random_length_resource_vtable_delete(p0: *mut RandomLengthResource) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn random_length_resource_vtable_is_cacheable(p0: *const RandomLengthResource) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn random_length_resource_vtable_unaccount(p0: *mut RandomLengthResource, p1: *mut Isolate) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn random_length_resource_vtable_estimate_memory_usage(p0: *const RandomLengthResource) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn random_length_resource_vtable_estimate_shared_memory_usage(
    p0: *const RandomLengthResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn random_length_resource_vtable_dispose(p0: *mut RandomLengthResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).dispose()
}

unsafe extern "C" fn random_length_resource_vtable_lock(p0: *const RandomLengthResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn random_length_resource_vtable_unlock(p0: *const RandomLengthResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn random_length_resource_vtable_data(p0: *const RandomLengthResource) -> *const u16 {
    (*p0).data().raw()
}

unsafe extern "C" fn random_length_resource_vtable_length(p0: *const RandomLengthResource) -> usize { (*p0).length() }

pub static RANDOM_LENGTH_RESOURCE_VTABLE: rt::Const<(rt::VTable<RandomLengthResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomLengthResourceVtable {
            destroy: random_length_resource_vtable_destroy,
            delete: random_length_resource_vtable_delete,
            is_cacheable: random_length_resource_vtable_is_cacheable,
            unaccount: random_length_resource_vtable_unaccount,
            estimate_memory_usage: random_length_resource_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: random_length_resource_vtable_estimate_shared_memory_usage,
            dispose: random_length_resource_vtable_dispose,
            lock: random_length_resource_vtable_lock,
            unlock: random_length_resource_vtable_unlock,
            data: random_length_resource_vtable_data,
            length: random_length_resource_vtable_length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomLengthOneByteResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut RandomLengthOneByteResource),
    pub delete: unsafe extern "C" fn(*mut RandomLengthOneByteResource),
    pub is_cacheable: unsafe extern "C" fn(*const RandomLengthOneByteResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut RandomLengthOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const RandomLengthOneByteResource) -> usize,
    pub estimate_shared_memory_usage:
        unsafe extern "C" fn(*const RandomLengthOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut RandomLengthOneByteResource),
    pub lock: unsafe extern "C" fn(*const RandomLengthOneByteResource),
    pub unlock: unsafe extern "C" fn(*const RandomLengthOneByteResource),
    pub data: unsafe extern "C" fn(*const RandomLengthOneByteResource) -> *const i8,
    pub length: unsafe extern "C" fn(*const RandomLengthOneByteResource) -> usize,
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_destroy(p0: *mut RandomLengthOneByteResource) {
    (*p0).destroy()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_delete(p0: *mut RandomLengthOneByteResource) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_is_cacheable(
    p0: *const RandomLengthOneByteResource,
) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_unaccount(
    p0: *mut RandomLengthOneByteResource,
    p1: *mut Isolate,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_estimate_memory_usage(
    p0: *const RandomLengthOneByteResource,
) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_estimate_shared_memory_usage(
    p0: *const RandomLengthOneByteResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_dispose(p0: *mut RandomLengthOneByteResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).dispose()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_lock(p0: *const RandomLengthOneByteResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_unlock(p0: *const RandomLengthOneByteResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_data(p0: *const RandomLengthOneByteResource) -> *const i8 {
    (*p0).data().raw()
}

unsafe extern "C" fn random_length_one_byte_resource_vtable_length(p0: *const RandomLengthOneByteResource) -> usize {
    (*p0).length()
}

pub static RANDOM_LENGTH_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<RandomLengthOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RandomLengthOneByteResourceVtable {
            destroy: random_length_one_byte_resource_vtable_destroy,
            delete: random_length_one_byte_resource_vtable_delete,
            is_cacheable: random_length_one_byte_resource_vtable_is_cacheable,
            unaccount: random_length_one_byte_resource_vtable_unaccount,
            estimate_memory_usage: random_length_one_byte_resource_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: random_length_one_byte_resource_vtable_estimate_shared_memory_usage,
            dispose: random_length_one_byte_resource_vtable_dispose,
            lock: random_length_one_byte_resource_vtable_lock,
            unlock: random_length_one_byte_resource_vtable_unlock,
            data: random_length_one_byte_resource_vtable_data,
            length: random_length_one_byte_resource_vtable_length,
        },
    },));

impl TestOneByteResourceWithDisposeControl {
    #[inline]
    pub unsafe fn dispose(&self) {
        *DISPOSE_CALLS.p().m() = (*DISPOSE_CALLS.p()).wrapping_add(1);
        if self.dispose {
            if !self.p().is_null() {
                ((*self.p().cast::<Ptr<TestOneByteResourceWithDisposeControlVtable>>()).delete)(self.p().raw());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResourceWithDisposeControlVtable {
    pub destroy: unsafe extern "C" fn(*mut TestOneByteResourceWithDisposeControl),
    pub delete: unsafe extern "C" fn(*mut TestOneByteResourceWithDisposeControl),
    pub is_cacheable: unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut TestOneByteResourceWithDisposeControl, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl) -> usize,
    pub estimate_shared_memory_usage:
        unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut TestOneByteResourceWithDisposeControl),
    pub lock: unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl),
    pub unlock: unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl),
    pub data: unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl) -> *const i8,
    pub length: unsafe extern "C" fn(*const TestOneByteResourceWithDisposeControl) -> usize,
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_destroy(
    p0: *mut TestOneByteResourceWithDisposeControl,
) {
    (*p0).destroy()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_delete(
    p0: *mut TestOneByteResourceWithDisposeControl,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_is_cacheable(
    p0: *const TestOneByteResourceWithDisposeControl,
) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_unaccount(
    p0: *mut TestOneByteResourceWithDisposeControl,
    p1: *mut Isolate,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_estimate_memory_usage(
    p0: *const TestOneByteResourceWithDisposeControl,
) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_estimate_shared_memory_usage(
    p0: *const TestOneByteResourceWithDisposeControl,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_dispose(
    p0: *mut TestOneByteResourceWithDisposeControl,
) {
    (*p0).dispose()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_lock(
    p0: *const TestOneByteResourceWithDisposeControl,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_unlock(
    p0: *const TestOneByteResourceWithDisposeControl,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_data(
    p0: *const TestOneByteResourceWithDisposeControl,
) -> *const i8 {
    Ptr::new(p0 as *mut TestOneByteResource).data().raw()
}

unsafe extern "C" fn test_one_byte_resource_with_dispose_control_vtable_length(
    p0: *const TestOneByteResourceWithDisposeControl,
) -> usize {
    Ptr::new(p0 as *mut TestOneByteResource).length()
}

pub static TEST_ONE_BYTE_RESOURCE_WITH_DISPOSE_CONTROL_VTABLE: rt::Const<(
    rt::VTable<TestOneByteResourceWithDisposeControlVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestOneByteResourceWithDisposeControlVtable {
        destroy: test_one_byte_resource_with_dispose_control_vtable_destroy,
        delete: test_one_byte_resource_with_dispose_control_vtable_delete,
        is_cacheable: test_one_byte_resource_with_dispose_control_vtable_is_cacheable,
        unaccount: test_one_byte_resource_with_dispose_control_vtable_unaccount,
        estimate_memory_usage: test_one_byte_resource_with_dispose_control_vtable_estimate_memory_usage,
        estimate_shared_memory_usage: test_one_byte_resource_with_dispose_control_vtable_estimate_shared_memory_usage,
        dispose: test_one_byte_resource_with_dispose_control_vtable_dispose,
        lock: test_one_byte_resource_with_dispose_control_vtable_lock,
        unlock: test_one_byte_resource_with_dispose_control_vtable_unlock,
        data: test_one_byte_resource_with_dispose_control_vtable_data,
        length: test_one_byte_resource_with_dispose_control_vtable_length,
    },
},));

pub unsafe extern "C" fn function_callback_for_proxy_test_c(p0: *const FunctionCallbackInfo<Value>) {
    function_callback_for_proxy_test(Ptr::new(p0))
}

/// Helper function to avoid compiler error: insufficient contextual information
/// to determine type when applying FUNCTION_ADDR to a template function.
pub unsafe fn address_of(callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>) -> usize {
    rt::fn_address(callback)
}

pub unsafe extern "C" fn fast_return_value_callback_c_object(p0: *const FunctionCallbackInfo<Value>) {
    fast_return_value_callback_object(Ptr::new(p0))
}

pub unsafe extern "C" fn callback_c(p0: *const FunctionCallbackInfo<Value>) { callback(Ptr::new(p0)) }

pub unsafe extern "C" fn symbol_accessor_getter_returns_default_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    symbol_accessor_getter_returns_default(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn throwing_symbol_accessor_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    throwing_symbol_accessor_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn throwing_property_handler_set_c(
    p0: u64,
    p1: u64,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    throwing_property_handler_set(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
}

pub unsafe extern "C" fn receive_message_c(p0: u64, p1: u64) { receive_message(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe extern "C" fn with_try_catch_c(p0: *const FunctionCallbackInfo<Value>) { with_try_catch(Ptr::new(p0)) }

pub unsafe extern "C" fn return_this_c(p0: *const FunctionCallbackInfo<Value>) { return_this(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunctionExtension {
    pub base: Extension,
    pub function: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
}

impl NativeFunctionExtension {
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        source: Ptr<i8>,
        fun: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        Extension::construct(self, name, source, 0, Ptr::null(), -1);
        self.m().vptr = Ptr::new(rt::table!(NATIVE_FUNCTION_EXTENSION_VTABLE));
        self.m().function = fun;
    }

    pub unsafe extern "C" fn echo_c(p0: *const FunctionCallbackInfo<Value>) { Self::echo(Ptr::new(p0)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunctionExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut NativeFunctionExtension),
    pub delete: unsafe extern "C" fn(*mut NativeFunctionExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut NativeFunctionExtension, *mut Isolate, u64) -> u64,
}

unsafe extern "C" fn native_function_extension_vtable_destroy(p0: *mut NativeFunctionExtension) { (*p0).destroy() }

unsafe extern "C" fn native_function_extension_vtable_delete(p0: *mut NativeFunctionExtension) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn native_function_extension_vtable_get_native_function_template(
    p0: *mut NativeFunctionExtension,
    p1: *mut Isolate,
    p2: u64,
) -> u64 {
    rt::same_bytes((*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2)))
}

pub static NATIVE_FUNCTION_EXTENSION_VTABLE: rt::Const<(rt::VTable<NativeFunctionExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NativeFunctionExtensionVtable {
            destroy: native_function_extension_vtable_destroy,
            delete: native_function_extension_vtable_delete,
            get_native_function_template: native_function_extension_vtable_get_native_function_template,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut FunctionExtension),
    pub delete: unsafe extern "C" fn(*mut FunctionExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut FunctionExtension, *mut Isolate, u64) -> u64,
}

pub unsafe extern "C" fn storing_error_callback_c(p0: *const i8, p1: *const i8) {
    storing_error_callback(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn dcheck_error_callback_c(p0: *const i8, p1: i32, p2: *const i8) {
    dcheck_error_callback(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe extern "C" fn test_dcheck_error_handler_c() { test_dcheck_error_handler() }

pub unsafe fn test_dcheck_error_handler() {
    V8::set_dcheck_error_handler(Some(dcheck_error_callback_c));
    *LAST_MESSAGE.p().m() = Ptr::null();
    *DCHECK_COUNT.p().m() = 0;
    // The DCHECK should be a noop in non-DEBUG builds.
    check_eq_3!(*DCHECK_COUNT.p(), 0, c"dcheck_count == 0");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGCFromWeakCallbacksClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGCFromWeakCallbacksClosure_2 {
    pub _empty: u8,
}

pub unsafe extern "C" fn y_setter_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
    y_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe extern "C" fn api_uncaught_exception_test_listener_c(p0: u64, p1: u64) {
    api_uncaught_exception_test_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

pub unsafe extern "C" fn security_test_callback_c(p0: u64, p1: u64, p2: u64) -> bool {
    security_test_callback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe extern "C" fn unreachable_getter_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    unreachable_getter(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn unreachable_setter_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
    unreachable_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe extern "C" fn unreachable_function_c(p0: *const FunctionCallbackInfo<Value>) {
    unreachable_function(Ptr::new(p0))
}

pub unsafe extern "C" fn access_always_blocked_c(p0: u64, p1: u64, p2: u64) -> bool {
    access_always_blocked(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe extern "C" fn access_always_allowed_c(p0: u64, p1: u64, p2: u64) -> bool {
    access_always_allowed(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe extern "C" fn access_counter_c(p0: u64, p1: u64, p2: u64) -> bool {
    access_counter(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe extern "C" fn test_version_c() { test_version() }

pub unsafe extern "C" fn global_object_instance_properties_get_c(
    p0: u64,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    global_object_instance_properties_get(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe extern "C" fn script_execution_callback_c(p0: *mut Isolate, p1: u64) {
    script_execution_callback(Ptr::new(p0), rt::same_bytes(p1))
}

pub unsafe extern "C" fn shadow_y_setter_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
    shadow_y_setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe extern "C" fn shadow_indexed_get_c(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    shadow_indexed_get(p0, Ptr::new(p1)) as u32
}

pub unsafe extern "C" fn shadow_named_get_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    shadow_named_get(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe extern "C" fn web_kit_like_c(p0: u64, p1: u64) { web_kit_like(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe extern "C" fn empty_handler_c(p0: *const FunctionCallbackInfo<Value>) { empty_handler(Ptr::new(p0)) }

pub unsafe extern "C" fn default_construct_handler_c(p0: *const FunctionCallbackInfo<Value>) {
    default_construct_handler(Ptr::new(p0))
}

/// These handlers instantiate a function the embedder considers safe in some
/// cases (e.g. "building object wrappers"), but those functions themselves were
/// not explicitly marked as side-effect-free.
pub unsafe fn default_construct_handler(info: Ptr<FunctionCallbackInfo<Value>>) {
    let context = info.get_isolate().get_current_context();
    rt::object!(context_scope = ContextScope::construct(context));
    Ptr::to(&mut Function::make(
        context,
        Some(empty_handler_c),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked()
    .new_instance_with_argc(context, 0, Ptr::null());
}

pub unsafe extern "C" fn no_side_effect_construct_handler_c(p0: *const FunctionCallbackInfo<Value>) {
    no_side_effect_construct_handler(Ptr::new(p0))
}

pub unsafe fn no_side_effect_construct_handler(info: Ptr<FunctionCallbackInfo<Value>>) {
    let context = info.get_isolate().get_current_context();
    rt::object!(context_scope = ContextScope::construct(context));
    Ptr::to(&mut Function::make(
        context,
        Some(empty_handler_c),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked()
    .new_instance_with_side_effect_type(context, 0, Ptr::null(), SideEffectType::HasNoSideEffect);
}

pub unsafe extern "C" fn no_side_effect_and_side_effect_construct_handler_c(p0: *const FunctionCallbackInfo<Value>) {
    no_side_effect_and_side_effect_construct_handler(Ptr::new(p0))
}

pub unsafe fn no_side_effect_and_side_effect_construct_handler(info: Ptr<FunctionCallbackInfo<Value>>) {
    let context = info.get_isolate().get_current_context();
    rt::object!(context_scope = ContextScope::construct(context));
    // Constructs an instance in a side-effect-free way, followed by another with
    // side effects.
    Ptr::to(&mut Function::make(
        context,
        Some(empty_handler_c),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked()
    .new_instance_with_side_effect_type(context, 0, Ptr::null(), SideEffectType::HasNoSideEffect);
    Ptr::to(&mut Function::make(
        context,
        Some(empty_handler_c),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked()
    .new_instance_with_argc(context, 0, Ptr::null());
}

impl CustomInSandboxAllocator {
    #[inline]
    pub unsafe fn allocate(&self, size: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<CustomInSandboxAllocatorVtable>>()).allocate_uninitialized)(
            self.p().raw(),
            size,
        ))
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, size: usize) -> Ptr<rt::c_void> {
        let result: usize = ((*self.address_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            self.address_space.raw(),
            0,
            Self::SIZE as usize,
            Self::ALIGN as usize,
            PagePermissions::ReadWrite as i32,
        );
        self.m().allocated_address = Ptr::new(result as *mut rt::c_void);
        self.allocated_address
    }

    #[inline]
    pub unsafe fn allocate_uninitialized_or_crash(&self, size: usize) -> Ptr<rt::c_void> {
        let allocation = Ptr::new(((*self.p().cast::<Ptr<CustomInSandboxAllocatorVtable>>()).allocate_uninitialized)(
            self.p().raw(),
            size,
        ));
        check_not_null!(allocation, c"(allocation) != nullptr");
        allocation
    }

    #[inline]
    pub unsafe fn free(&self, allocation: Ptr<rt::c_void>) {
        if allocation.is_null() {
            return;
        }
        ((*self.address_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
            self.address_space.raw(),
            allocation.raw() as usize,
            Self::SIZE as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomInSandboxAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut CustomInSandboxAllocator),
    pub delete: unsafe extern "C" fn(*mut CustomInSandboxAllocator),
    pub allocate: unsafe extern "C" fn(*mut CustomInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut CustomInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized_or_crash: unsafe extern "C" fn(*mut CustomInSandboxAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut CustomInSandboxAllocator, *mut rt::c_void),
}

unsafe extern "C" fn custom_in_sandbox_allocator_vtable_destroy(p0: *mut CustomInSandboxAllocator) { (*p0).destroy() }

unsafe extern "C" fn custom_in_sandbox_allocator_vtable_delete(p0: *mut CustomInSandboxAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn custom_in_sandbox_allocator_vtable_allocate(
    p0: *mut CustomInSandboxAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate(p1).raw()
}

unsafe extern "C" fn custom_in_sandbox_allocator_vtable_allocate_uninitialized(
    p0: *mut CustomInSandboxAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized(p1).raw()
}

unsafe extern "C" fn custom_in_sandbox_allocator_vtable_allocate_uninitialized_or_crash(
    p0: *mut CustomInSandboxAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized_or_crash(p1).raw()
}

unsafe extern "C" fn custom_in_sandbox_allocator_vtable_free(p0: *mut CustomInSandboxAllocator, p1: *mut rt::c_void) {
    (*p0).free(Ptr::new(p1))
}

pub static CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<CustomInSandboxAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomInSandboxAllocatorVtable {
            destroy: custom_in_sandbox_allocator_vtable_destroy,
            delete: custom_in_sandbox_allocator_vtable_delete,
            allocate: custom_in_sandbox_allocator_vtable_allocate,
            allocate_uninitialized: custom_in_sandbox_allocator_vtable_allocate_uninitialized,
            allocate_uninitialized_or_crash: custom_in_sandbox_allocator_vtable_allocate_uninitialized_or_crash,
            free: custom_in_sandbox_allocator_vtable_free,
        },
    },));

impl CustomArrayBufferAllocator {
    #[inline]
    pub unsafe fn allocate(&self, size: usize) -> Ptr<rt::c_void> {
        let result: usize = ((*self.address_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            self.address_space.raw(),
            0,
            Self::SIZE as usize,
            Self::ALIGN as usize,
            PagePermissions::ReadWrite as i32,
        );
        self.m().allocated_address = Ptr::new(result as *mut rt::c_void);
        self.allocated_address
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, size: usize) -> Ptr<rt::c_void> {
        let result: usize = ((*self.address_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            self.address_space.raw(),
            0,
            Self::SIZE as usize,
            Self::ALIGN as usize,
            PagePermissions::ReadWrite as i32,
        );
        self.m().allocated_address = Ptr::new(result as *mut rt::c_void);
        self.allocated_address
    }

    #[inline]
    pub unsafe fn free(&self, p: Ptr<rt::c_void>, size: usize) {
        ((*self.address_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
            self.address_space.raw(),
            p.raw() as usize,
            Self::SIZE as usize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomArrayBufferAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut CustomArrayBufferAllocator),
    pub delete: unsafe extern "C" fn(*mut CustomArrayBufferAllocator),
    pub allocate: unsafe extern "C" fn(*mut CustomArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut CustomArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut CustomArrayBufferAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const CustomArrayBufferAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut CustomArrayBufferAllocator) -> *mut PageAllocator,
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_destroy(p0: *mut CustomArrayBufferAllocator) {
    (*p0).destroy()
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_delete(p0: *mut CustomArrayBufferAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_allocate(
    p0: *mut CustomArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate(p1).raw()
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_allocate_uninitialized(
    p0: *mut CustomArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized(p1).raw()
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_free(
    p0: *mut CustomArrayBufferAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) {
    (*p0).free(Ptr::new(p1), p2)
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_max_allocation_size(
    p0: *const CustomArrayBufferAllocator,
) -> usize {
    Ptr::new(p0 as *mut ArrayBufferAllocator).max_allocation_size()
}

unsafe extern "C" fn custom_array_buffer_allocator_vtable_get_page_allocator(
    p0: *mut CustomArrayBufferAllocator,
) -> *mut PageAllocator {
    let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
    p_.raw()
}

pub static CUSTOM_ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<CustomArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomArrayBufferAllocatorVtable {
            destroy: custom_array_buffer_allocator_vtable_destroy,
            delete: custom_array_buffer_allocator_vtable_delete,
            allocate: custom_array_buffer_allocator_vtable_allocate,
            allocate_uninitialized: custom_array_buffer_allocator_vtable_allocate_uninitialized,
            free: custom_array_buffer_allocator_vtable_free,
            max_allocation_size: custom_array_buffer_allocator_vtable_max_allocation_size,
            get_page_allocator: custom_array_buffer_allocator_vtable_get_page_allocator,
        },
    },));

pub unsafe extern "C" fn event_handler_c(p0: *const JitCodeEvent) { event_handler(Ptr::new(p0)) }

pub unsafe extern "C" fn wasm_event_handler_c(p0: *const JitCodeEvent) { wasm_event_handler(Ptr::new(p0)) }

pub unsafe extern "C" fn error_level_listener_c(p0: u64, p1: u64) {
    error_level_listener(rt::same_bytes(p0), rt::same_bytes(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPromiseHookChainParentClosure {
    pub _empty: u8,
}

impl TestPromiseHookChainParentClosure {
    #[inline]
    pub unsafe fn __invoke(info: Ptr<FunctionCallbackInfo<Value>>) { rt::zeroed!(Self).call(info); }

    pub unsafe extern "C" fn __invoke_c(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, info: Ptr<FunctionCallbackInfo<Value>>) {}
}

pub unsafe extern "C" fn spaghetti_incident_c(p0: *const FunctionCallbackInfo<Value>) {
    spaghetti_incident(Ptr::new(p0))
}

pub unsafe extern "C" fn prologue_callback_c(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
    prologue_callback(Ptr::new(p0), p1, p2)
}

pub unsafe extern "C" fn epilogue_callback_c(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
    epilogue_callback(Ptr::new(p0), p1, p2)
}

pub unsafe extern "C" fn prologue_callback_second_c(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
    prologue_callback_second(Ptr::new(p0), p1, p2)
}

pub unsafe extern "C" fn epilogue_callback_second_c(p0: *mut Isolate, p1: GCType, p2: GCCallbackFlags) {
    epilogue_callback_second(Ptr::new(p0), p1, p2)
}

pub unsafe extern "C" fn prologue_callback_new_c(
    p0: *mut Isolate,
    p1: GCType,
    p2: GCCallbackFlags,
    p3: *mut rt::c_void,
) {
    prologue_callback_new(Ptr::new(p0), p1, p2, Ptr::new(p3))
}

pub unsafe extern "C" fn epilogue_callback_new_c(
    p0: *mut Isolate,
    p1: GCType,
    p2: GCCallbackFlags,
    p3: *mut rt::c_void,
) {
    epilogue_callback_new(Ptr::new(p0), p1, p2, Ptr::new(p3))
}

pub unsafe extern "C" fn has_own_property_indexed_property_query_c(
    p0: u32,
    p1: *const PropertyCallbackInfo<Integer>,
) -> u32 {
    has_own_property_indexed_property_query(p0, Ptr::new(p1)) as u32
}

pub unsafe extern "C" fn non_object_this_c(p0: *const FunctionCallbackInfo<Value>) { non_object_this(Ptr::new(p0)) }

pub unsafe extern "C" fn call_completed_callback1_c(p0: *mut Isolate) { call_completed_callback1(Ptr::new(p0)) }

pub unsafe extern "C" fn call_completed_callback2_c(p0: *mut Isolate) { call_completed_callback2(Ptr::new(p0)) }

pub unsafe extern "C" fn before_call_entered_callback1_c(p0: *mut Isolate) {
    before_call_entered_callback1(Ptr::new(p0))
}

pub unsafe extern "C" fn before_call_entered_callback2_c(p0: *mut Isolate) {
    before_call_entered_callback2(Ptr::new(p0))
}

pub unsafe extern "C" fn microtask_three_c(p0: u64) { microtask_three(rt::same_bytes(p0)) }

pub unsafe extern "C" fn increment_counter_microtask_c(p0: u64) { increment_counter_microtask(rt::same_bytes(p0)) }

pub unsafe extern "C" fn microtasks_completed_callback_c(p0: *mut Isolate, p1: *mut rt::c_void) {
    microtasks_completed_callback(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn regress808911_microtask_callback_c(p0: u64) {
    regress808911_microtask_callback(rt::same_bytes(p0))
}

pub unsafe extern "C" fn regress808911_current_context_wrapper_c(p0: *const FunctionCallbackInfo<Value>) {
    regress808911_current_context_wrapper(Ptr::new(p0))
}

pub unsafe fn regress808911_current_context_wrapper(info: Ptr<FunctionCallbackInfo<Value>>) {
    // So here we expect "current context" to be context1 and
    // "entered or microtask context" to be context2.
    let isolate = info.get_isolate();
    check!(
        isolate.get_current_context().ne(Ptr::to(&mut isolate.get_entered_or_microtask_context())),
        c"isolate->GetCurrentContext() != isolate->GetEnteredOrMicrotaskContext()"
    );
    let object = isolate.get_current_context().get_microtask_queue();
    ((*object.cast::<Ptr<MicrotaskQueueVtable>>()).enqueue_microtask_3)(
        object.raw(),
        isolate.raw(),
        Some(regress808911_microtask_callback_c),
        rt::same_bytes(Local::<Data>::from_local_external(External::make(
            isolate,
            isolate.cast(),
            EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
        ))),
    );
    isolate.perform_microtask_checkpoint();
}

pub unsafe extern "C" fn test_semaphore_interruption_c() { test_semaphore_interruption() }

pub unsafe extern "C" fn unreachable_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    unreachable_callback(Ptr::new(p0))
}

pub unsafe extern "C" fn catcher_callback_c(p0: *const FunctionCallbackInfo<Value>) { catcher_callback(Ptr::new(p0)) }

pub unsafe extern "C" fn has_own_property_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    has_own_property_callback(Ptr::new(p0))
}

pub unsafe extern "C" fn small_scripts_interrupt_callback_c(p0: *mut Isolate, p1: *mut rt::c_void) {
    small_scripts_interrupt_callback(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn disallow_js_interrupt_callback_c(p0: *mut Isolate, p1: *mut rt::c_void) {
    disallow_js_interrupt_callback(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn function_new_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    function_new_callback(Ptr::new(p0))
}

pub unsafe extern "C" fn setter_which_expects_this_and_holder_to_differ_c(
    p0: u64,
    p1: u64,
    p2: *const PropertyCallbackInfo<Boolean>,
) {
    setter_which_expects_this_and_holder_to_differ(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe extern "C" fn returns_symbol_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    returns_symbol_callback(Ptr::new(p0))
}

pub unsafe extern "C" fn storing_event_logger_callback_c(p0: *const i8, p1: i32) {
    storing_event_logger_callback(Ptr::new(p0), p1)
}

pub unsafe extern "C" fn resolve_callback_c(p0: *const FunctionCallbackInfo<Value>) { resolve_callback(Ptr::new(p0)) }

pub unsafe extern "C" fn unexpected_module_resolve_callback_c(p0: u64, p1: u64, p2: u64, p3: u64) -> u64 {
    rt::same_bytes(unexpected_module_resolve_callback(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
    ))
}

pub unsafe extern "C" fn unexpected_synthetic_module_evaluation_steps_callback_c(p0: u64, p1: u64) -> u64 {
    rt::same_bytes(unexpected_synthetic_module_evaluation_steps_callback(rt::same_bytes(p0), rt::same_bytes(p1)))
}

pub unsafe fn create_and_instantiate_synthetic_module(
    isolate: Ptr<Isolate>,
    module_name: Local<String>,
    context: Local<Context>,
    export_names: Ptr<span<Local<String>>>,
    evaluation_steps: Option<unsafe extern "C" fn(u64, u64) -> u64>,
) -> Local<Module> {
    let module = Module::create_synthetic_module(isolate, module_name, export_names, evaluation_steps, Local::new());
    module.instantiate_module_2(context, Some(unexpected_module_resolve_callback_c), None).to_checked();
    module
}

pub unsafe extern "C" fn module_evaluate_terminate_execution_c(p0: *const FunctionCallbackInfo<Value>) {
    module_evaluate_terminate_execution(Ptr::new(p0))
}

pub unsafe extern "C" fn no_abort_on_uncaught_exception_c(p0: *mut Isolate) -> bool {
    no_abort_on_uncaught_exception(Ptr::new(p0))
}

pub unsafe extern "C" fn call_eval_c(p0: *const FunctionCallbackInfo<Value>) { call_eval(Ptr::new(p0)) }

pub unsafe extern "C" fn ensure_holder_is_js_global_proxy_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    ensure_holder_is_js_global_proxy(rt::same_bytes(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckResolveModuleWithImportSourceClosure {
    pub _empty: u8,
}

impl TestMicrotaskContextShouldBeNativeContextClosure {
    pub unsafe extern "C" fn __invoke_c(p0: *const FunctionCallbackInfo<Value>) { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke_c)
    }
}

pub unsafe extern "C" fn fast_calls_error_callback_c(p0: *const i8, p1: *const i8) {
    fast_calls_error_callback(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFastApiCallsStringClosure_8 {
    pub _empty: u8,
}

impl TestFastApiCallsStringClosure_8 {
    #[inline]
    pub unsafe fn call(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestFastApiCallsStringClosure_9 {
    pub _empty: u8,
}

impl TestFastApiCallsStringClosure_9 {
    #[inline]
    pub unsafe fn call(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricsRecorderVtable {
    pub destroy: unsafe extern "C" fn(*mut MetricsRecorder),
    pub delete: unsafe extern "C" fn(*mut MetricsRecorder),
    pub add_main_thread_event: unsafe extern "C" fn(*mut MetricsRecorder, *const GarbageCollectionFullCycle, usize),
    pub add_main_thread_event_2:
        unsafe extern "C" fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadIncrementalMark, usize),
    pub add_main_thread_event_3:
        unsafe extern "C" fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadBatchedIncrementalMark, usize),
    pub add_main_thread_event_4:
        unsafe extern "C" fn(*mut MetricsRecorder, *const GarbageCollectionFullMainThreadIncrementalSweep, usize),
    pub add_main_thread_event_5: unsafe extern "C" fn(
        *mut MetricsRecorder,
        *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
        usize,
    ),
    pub add_main_thread_event_6: unsafe extern "C" fn(*mut MetricsRecorder, *const GarbageCollectionYoungCycle, usize),
    pub add_main_thread_event_7: unsafe extern "C" fn(*mut MetricsRecorder, *const WasmModuleDecoded, usize),
    pub add_main_thread_event_8: unsafe extern "C" fn(*mut MetricsRecorder, *const WasmModuleCompiled, usize),
    pub add_main_thread_event_9: unsafe extern "C" fn(*mut MetricsRecorder, *const WasmModuleInstantiated, usize),
    pub add_thread_safe_event: unsafe extern "C" fn(*mut MetricsRecorder, *const WasmModulesPerIsolate),
    pub notify_isolate_disposal: unsafe extern "C" fn(*mut MetricsRecorder),
}

unsafe extern "C" fn metrics_recorder_vtable_destroy(p0: *mut MetricsRecorder) { (*p0).destroy() }

unsafe extern "C" fn metrics_recorder_vtable_delete(p0: *mut MetricsRecorder) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event(
    p0: *mut MetricsRecorder,
    p1: *const GarbageCollectionFullCycle,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder).add_main_thread_event(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_2(
    p0: *mut MetricsRecorder,
    p1: *const GarbageCollectionFullMainThreadIncrementalMark,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder)
        .add_main_thread_event_garbage_collection_full_main_thread_incremental_mark(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_3(
    p0: *mut MetricsRecorder,
    p1: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder).add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
        Ptr::new(p1),
        rt::same_bytes(p2),
    )
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_4(
    p0: *mut MetricsRecorder,
    p1: *const GarbageCollectionFullMainThreadIncrementalSweep,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder)
        .add_main_thread_event_garbage_collection_full_main_thread_incremental_sweep(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_5(
    p0: *mut MetricsRecorder,
    p1: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder).add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        Ptr::new(p1),
        rt::same_bytes(p2),
    )
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_6(
    p0: *mut MetricsRecorder,
    p1: *const GarbageCollectionYoungCycle,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder).add_main_thread_event_garbage_collection_young_cycle(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_7(
    p0: *mut MetricsRecorder,
    p1: *const WasmModuleDecoded,
    p2: usize,
) {
    (*p0).add_main_thread_event(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_8(
    p0: *mut MetricsRecorder,
    p1: *const WasmModuleCompiled,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder).add_main_thread_event_wasm_module_compiled(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_main_thread_event_9(
    p0: *mut MetricsRecorder,
    p1: *const WasmModuleInstantiated,
    p2: usize,
) {
    Ptr::new(p0 as *mut Recorder).add_main_thread_event_wasm_module_instantiated(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn metrics_recorder_vtable_add_thread_safe_event(
    p0: *mut MetricsRecorder,
    p1: *const WasmModulesPerIsolate,
) {
    (*p0).add_thread_safe_event(Ptr::new(p1))
}

unsafe extern "C" fn metrics_recorder_vtable_notify_isolate_disposal(p0: *mut MetricsRecorder) {
    Ptr::new(p0 as *mut Recorder).notify_isolate_disposal()
}

pub static METRICS_RECORDER_VTABLE: rt::Const<(rt::VTable<MetricsRecorderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MetricsRecorderVtable {
        destroy: metrics_recorder_vtable_destroy,
        delete: metrics_recorder_vtable_delete,
        add_main_thread_event: metrics_recorder_vtable_add_main_thread_event,
        add_main_thread_event_2: metrics_recorder_vtable_add_main_thread_event_2,
        add_main_thread_event_3: metrics_recorder_vtable_add_main_thread_event_3,
        add_main_thread_event_4: metrics_recorder_vtable_add_main_thread_event_4,
        add_main_thread_event_5: metrics_recorder_vtable_add_main_thread_event_5,
        add_main_thread_event_6: metrics_recorder_vtable_add_main_thread_event_6,
        add_main_thread_event_7: metrics_recorder_vtable_add_main_thread_event_7,
        add_main_thread_event_8: metrics_recorder_vtable_add_main_thread_event_8,
        add_main_thread_event_9: metrics_recorder_vtable_add_main_thread_event_9,
        add_thread_safe_event: metrics_recorder_vtable_add_thread_safe_event,
        notify_isolate_disposal: metrics_recorder_vtable_notify_isolate_disposal,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeEvalClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeEvalClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeEvalClosure_3 {
    pub _empty: u8,
}

impl TestCodeLikeEvalClosure_3 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: false,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeEvalClosure_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionClosure_3 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionClosure_3 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: false,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionClosure_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionToStringNotCalledWhenReplacedClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionToStringNotCalledWhenReplacedClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionToStringIsFallbackClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionToStringIsFallbackClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionToStringIsFallbackClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: true,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionToStringIsFallbackClosure_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackSkippedOnAssembledSourceWhenCodegenAllowedClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackSkippedOnAssembledSourceWhenCodegenAllowedClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionCallbackSkippedOnAssembledSourceWhenCodegenAllowedClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        *CALLBACK_CALL_COUNT.p().m() = (*CALLBACK_CALL_COUNT.p()).wrapping_add(1);
        // fall back to ToString()
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: true,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackCalledOncePerCodeLikeArgumentClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackCalledOncePerCodeLikeArgumentClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionCallbackCalledOncePerCodeLikeArgumentClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        *TEST_CODE_LIKE_FUNCTION_CALLBACK_CALLED_ONCE_PER_CODE_LIKE_ARGUMENT_CALLBACK_CALL_COUNT.p().m() =
            (*TEST_CODE_LIKE_FUNCTION_CALLBACK_CALLED_ONCE_PER_CODE_LIKE_ARGUMENT_CALLBACK_CALL_COUNT.p())
                .wrapping_add(1);
        // fall back to ToString()
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: true,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackCalledOnlyForCodeLikeArgumentClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackCalledOnlyForCodeLikeArgumentClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionCallbackCalledOnlyForCodeLikeArgumentClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        *TEST_CODE_LIKE_FUNCTION_CALLBACK_CALLED_ONLY_FOR_CODE_LIKE_ARGUMENT_CALLBACK_CALL_COUNT.p().m() =
            (*TEST_CODE_LIKE_FUNCTION_CALLBACK_CALLED_ONLY_FOR_CODE_LIKE_ARGUMENT_CALLBACK_CALL_COUNT.p())
                .wrapping_add(1);
        // fall back to ToString()
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: true,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackRejectionStopsArgumentConversionClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionCallbackRejectionStopsArgumentConversionClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionCallbackRejectionStopsArgumentConversionClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        *TEST_CODE_LIKE_FUNCTION_CALLBACK_REJECTION_STOPS_ARGUMENT_CONVERSION_CALLBACK_CALL_COUNT.p().m() =
            (*TEST_CODE_LIKE_FUNCTION_CALLBACK_REJECTION_STOPS_ARGUMENT_CONVERSION_CALLBACK_CALL_COUNT.p())
                .wrapping_add(1);
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: false,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeOtherDynamicFunctionConstructorsUseCallbackClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeOtherDynamicFunctionConstructorsUseCallbackClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeOtherDynamicFunctionConstructorsUseCallbackClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        *TEST_CODE_LIKE_OTHER_DYNAMIC_FUNCTION_CONSTRUCTORS_USE_CALLBACK_CALLBACK_CALL_COUNT.p().m() =
            (*TEST_CODE_LIKE_OTHER_DYNAMIC_FUNCTION_CONSTRUCTORS_USE_CALLBACK_CALLBACK_CALL_COUNT.p()).wrapping_add(1);
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: true,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionMixedParameterListClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodeLikeFunctionMixedParameterListClosure_2 {
    pub _empty: u8,
}

impl TestCodeLikeFunctionMixedParameterListClosure_2 {
    #[inline]
    pub unsafe fn __invoke(
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        rt::zeroed!(Self).call(context, source, is_code_like)
    }

    pub unsafe extern "C" fn __invoke_c(p0: u64, p1: u64, p2: bool) -> rt::Words<u64, u64> {
        rt::same_bytes(Self::__invoke(rt::same_bytes(p0), rt::same_bytes(p1), p2))
    }

    #[inline]
    pub unsafe fn call(
        &self,
        context: Local<Context>,
        source: Local<Value>,
        is_code_like: bool,
    ) -> ModifyCodeGenerationFromStringsResult {
        *TEST_CODE_LIKE_FUNCTION_MIXED_PARAMETER_LIST_CALLBACK_CALL_COUNT.p().m() =
            (*TEST_CODE_LIKE_FUNCTION_MIXED_PARAMETER_LIST_CALLBACK_CALL_COUNT.p()).wrapping_add(1);
        ModifyCodeGenerationFromStringsResult {
            codegen_allowed: true,
            modified_source: MaybeLocal::from_local(Local::<String>::new()),
        }
    }
}

pub unsafe extern "C" fn mock_sab_constructor_enabled_callback_c(p0: u64) -> bool {
    mock_sab_constructor_enabled_callback(rt::same_bytes(p0))
}

pub unsafe extern "C" fn mock_sab_constructor_disabled_callback_c(p0: u64) -> bool {
    mock_sab_constructor_disabled_callback(rt::same_bytes(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowEmbedderObjectsVtable {
    pub freeze_embedder_object_and_get_children:
        unsafe extern "C" fn(*mut AllowEmbedderObjects, u64, *mut LocalVector<Object>) -> bool,
}

unsafe extern "C" fn allow_embedder_objects_vtable_freeze_embedder_object_and_get_children(
    p0: *mut AllowEmbedderObjects,
    p1: u64,
    p2: *mut LocalVector<Object>,
) -> bool {
    (*p0).freeze_embedder_object_and_get_children(rt::same_bytes(p1), Ptr::new(p2))
}

pub static ALLOW_EMBEDDER_OBJECTS_VTABLE: rt::Const<(rt::VTable<AllowEmbedderObjectsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllowEmbedderObjectsVtable {
            freeze_embedder_object_and_get_children:
                allow_embedder_objects_vtable_freeze_embedder_object_and_get_children,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HiddenDataDelegateVtable {
    pub freeze_embedder_object_and_get_children:
        unsafe extern "C" fn(*mut HiddenDataDelegate, u64, *mut LocalVector<Object>) -> bool,
}

pub unsafe extern "C" fn get_isolate_preserved_continuation_data_c(p0: *const FunctionCallbackInfo<Value>) {
    get_isolate_preserved_continuation_data(Ptr::new(p0))
}

pub unsafe extern "C" fn read_cpp_heap_external_callback_c(p0: *const FunctionCallbackInfo<Value>) {
    read_cpp_heap_external_callback(Ptr::new(p0))
}

pub unsafe extern "C" fn read_cpp_heap_external_property_callback_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    read_cpp_heap_external_property_callback(rt::same_bytes(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMaglevFastProxyCheckTrapResultLazyDeoptClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunNoHeapWritesInterruptWithStackTraceClosure {
    pub _empty: u8,
}
