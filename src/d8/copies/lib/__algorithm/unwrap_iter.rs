//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::include::v8_persistent_handle::Global_ArrayBuffer;
use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_Global_ArrayBuffer_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_string_Counter_ptr_ptr;
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_49cd, __to_address_AsyncContext_ptr, __to_address_const_shared_ptr_BackingStore, __to_address_ef7d,
    __to_address_f98f, __to_address_pair_string_Counter_ptr, __to_address_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::pair::pair_string_Counter_ptr;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::copies::lib::unordered_map::__hash_map_iterator_a77a;

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d95f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ostream_iterator_string_0 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_ostream_iterator_string_0 {
    #[inline]
    pub unsafe fn __rewrap(p1: ostream_iterator_string, __iter: ostream_iterator_string) -> ostream_iterator_string {
        __iter
    }
}

impl __unwrap_iter_impl_d95f {
    #[inline]
    pub unsafe fn __unwrap(__i: __hash_map_iterator_a77a) -> __hash_map_iterator_a77a { __i }
}

impl __unwrap_iter_impl_ostream_iterator_string_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: ostream_iterator_string) -> ostream_iterator_string { __i }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_dcea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_fa47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e07f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_string_Counter_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_shared_ptr_BackingStore_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2e85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ab90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AsyncContext_ptr_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_e07f {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Global_ArrayBuffer_ptr,
        __unwrapped_iter: *mut Global_ArrayBuffer,
    ) -> __wrap_iter_Global_ArrayBuffer_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_ef7d(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_string_Counter_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_string_Counter_ptr,
        __unwrapped_iter: *mut pair_string_Counter_ptr,
    ) -> *mut pair_string_Counter_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_Counter_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_shared_ptr_BackingStore_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut __Cr_shared_ptr_BackingStore_e6e27,
        __unwrapped_iter: *mut __Cr_shared_ptr_BackingStore_e6e27,
    ) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_2e85 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut tuple_Global_Promise_67ea,
        __unwrapped_iter: *mut tuple_Global_Promise_67ea,
    ) -> *mut tuple_Global_Promise_67ea {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_49cd(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ab90 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut unique_ptr_SerializationData,
        __unwrapped_iter: *mut unique_ptr_SerializationData,
    ) -> *mut unique_ptr_SerializationData {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_unique_ptr_SerializationData(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AsyncContext_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut AsyncContext,
        __unwrapped_iter: *mut *mut AsyncContext,
    ) -> *mut *mut AsyncContext {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AsyncContext_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_dcea {
    #[inline]
    pub unsafe fn __unwrap(
        __i: *const __Cr_shared_ptr_BackingStore_e6e27,
    ) -> *const __Cr_shared_ptr_BackingStore_e6e27 {
        __to_address_const_shared_ptr_BackingStore(__i)
    }
}

impl __unwrap_iter_impl_fa47 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_string_Counter_ptr_ptr) -> *mut pair_string_Counter_ptr {
        __to_address_f98f(__i)
    }
}

impl __unwrap_iter_impl_e07f {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Global_ArrayBuffer_ptr) -> *mut Global_ArrayBuffer {
        __to_address_ef7d(__i)
    }
}

impl __unwrap_iter_impl_pair_string_Counter_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_string_Counter_ptr) -> *mut pair_string_Counter_ptr {
        __to_address_pair_string_Counter_ptr(__i)
    }
}

impl __unwrap_iter_impl_shared_ptr_BackingStore_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut __Cr_shared_ptr_BackingStore_e6e27) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
        __Cr___to_address_shared_ptr_BackingStore_shared_ptr_BackingStore_ptr_141_ac09b(__i)
    }
}

impl __unwrap_iter_impl_2e85 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut tuple_Global_Promise_67ea) -> *mut tuple_Global_Promise_67ea {
        __to_address_49cd(__i)
    }
}

impl __unwrap_iter_impl_ab90 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut unique_ptr_SerializationData) -> *mut unique_ptr_SerializationData {
        __to_address_unique_ptr_SerializationData(__i)
    }
}

impl __unwrap_iter_impl_AsyncContext_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut AsyncContext) -> *mut *mut AsyncContext { __to_address_AsyncContext_ptr(__i) }
}

#[inline]
pub unsafe fn __unwrap_iter_bd12(
    __i: *const __Cr_shared_ptr_BackingStore_e6e27,
) -> *const __Cr_shared_ptr_BackingStore_e6e27 {
    __unwrap_iter_impl_dcea::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d51f(__i: __hash_map_iterator_a77a) -> __hash_map_iterator_a77a {
    __unwrap_iter_impl_d95f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9a63(__i: __wrap_iter_pair_string_Counter_ptr_ptr) -> *mut pair_string_Counter_ptr {
    __unwrap_iter_impl_fa47::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8f60(__i: __wrap_iter_Global_ArrayBuffer_ptr) -> *mut Global_ArrayBuffer {
    __unwrap_iter_impl_e07f::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ed49(__i: ostream_iterator_string) -> ostream_iterator_string {
    __unwrap_iter_impl_ostream_iterator_string_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f061(__i: *mut pair_string_Counter_ptr) -> *mut pair_string_Counter_ptr {
    __unwrap_iter_impl_pair_string_Counter_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4d9f(
    __i: *mut __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    __unwrap_iter_impl_shared_ptr_BackingStore_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_771b(__i: *mut tuple_Global_Promise_67ea) -> *mut tuple_Global_Promise_67ea {
    __unwrap_iter_impl_2e85::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1fe9(__i: *mut unique_ptr_SerializationData) -> *mut unique_ptr_SerializationData {
    __unwrap_iter_impl_ab90::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7136(__i: *mut *mut AsyncContext) -> *mut *mut AsyncContext {
    __unwrap_iter_impl_AsyncContext_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_8535(
    __orig_iter: __wrap_iter_Global_ArrayBuffer_ptr,
    __iter: *mut Global_ArrayBuffer,
) -> __wrap_iter_Global_ArrayBuffer_ptr {
    __unwrap_iter_impl_e07f::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8f85(
    __orig_iter: ostream_iterator_string,
    __iter: ostream_iterator_string,
) -> ostream_iterator_string {
    __unwrap_iter_impl_ostream_iterator_string_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4848(
    __orig_iter: *mut pair_string_Counter_ptr,
    __iter: *mut pair_string_Counter_ptr,
) -> *mut pair_string_Counter_ptr {
    __unwrap_iter_impl_pair_string_Counter_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9d30(
    __orig_iter: *mut __Cr_shared_ptr_BackingStore_e6e27,
    __iter: *mut __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    __unwrap_iter_impl_shared_ptr_BackingStore_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3765(
    __orig_iter: *mut tuple_Global_Promise_67ea,
    __iter: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    __unwrap_iter_impl_2e85::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5107(
    __orig_iter: *mut unique_ptr_SerializationData,
    __iter: *mut unique_ptr_SerializationData,
) -> *mut unique_ptr_SerializationData {
    __unwrap_iter_impl_ab90::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8dc1(
    __orig_iter: *mut *mut AsyncContext,
    __iter: *mut *mut AsyncContext,
) -> *mut *mut AsyncContext {
    __unwrap_iter_impl_AsyncContext_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}
