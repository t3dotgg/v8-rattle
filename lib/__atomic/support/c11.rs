//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::lib::__atomic::clear_padding::{
    __Cr___atomic_cas_with_clear_padding_T_T_Lambda_ref_45_3c6cb,
    __Cr___atomic_cas_with_clear_padding_T_T_Lambda_ref_45_a9efd,
};
use crate::lib::__atomic::memory_order::{
    memory_order, memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
#[cfg(feature = "v8")]
use crate::lib::__atomic::clear_padding::__atomic_cas_with_clear_padding_FreelistHead_ptr;
#[cfg(feature = "v8")]
use crate::src::base::enum_set::EnumSet;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore_Flag;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name_Hash;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTableEntry, ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_FreelistHead;
#[cfg(feature = "v8")]
use crate::src::sandbox::tagged_payload::TaggedPayload;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_4cd1b<_Tp> {
    pub __a_value: _Tp,
}

pub type __Cr___cxx_atomic_base_impl_fn_5cd89 = __Cr___cxx_atomic_base_impl_4cd1b<
    Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    >,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_base_impl_EnumSet_Flag_u16 = __Cr___cxx_atomic_base_impl_4cd1b<EnumSet<BackingStore_Flag, u16>>;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_base_impl_a07a1<_Tp> {
    pub __a_value: _Tp,
}

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_base_impl_FreelistHead_a9651 =
    __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_base_impl_FreelistHead_cd901 =
    __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_base_impl_FreelistHead_f6780 =
    __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_base_impl_FreelistHead_779b7 =
    __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_base_impl_FreelistHead_3358f =
    __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>>;

pub type __Cr___cxx_atomic_base_impl_fn_809fc =
    __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>;

impl<_Tp: Copy> __Cr___cxx_atomic_base_impl_4cd1b<_Tp> {
    #[inline]
    pub unsafe fn new(__value: _Tp) -> Self { Self { __a_value: __value } }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>> {
    #[inline]
    pub unsafe fn new(__value: SegmentedTable_FreelistHead<T, N>) -> Self { Self { __a_value: __value } }
}

#[inline]
pub unsafe fn __cxx_atomic_thread_fence(__order: memory_order) { rt::atomic_thread_fence(__order as i32); }

#[inline]
pub unsafe fn __cxx_atomic_signal_fence(__order: memory_order) { rt::atomic_signal_fence(__order as i32); }

pub unsafe fn __cxx_atomic_store<_Tp: Copy>(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
    __val: _Tp,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

#[cfg(feature = "v8")]
pub unsafe fn __cxx_atomic_store___cxx_atomic_base_impl_FreelistHead_ptr<T: Copy, const N: usize>(
    __a: *mut __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    __val: SegmentedTable_FreelistHead<T, N>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load<_Tp: Copy>(
    __a: *const __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
    __order: memory_order,
) -> _Tp {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

#[cfg(feature = "v8")]
pub unsafe fn __cxx_atomic_load___cxx_atomic_base_impl_FreelistHead_ptr<T: Copy, const N: usize>(
    __a: *const __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    __order: memory_order,
) -> SegmentedTable_FreelistHead<T, N> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}

pub unsafe fn __cxx_atomic_exchange<_Tp: Copy>(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
    __value: _Tp,
    __order: memory_order,
) -> _Tp {
    rt::atomic_exchange(&raw mut (*__a).__a_value, __value, __order as i32)
}

#[inline]
pub unsafe fn __to_failure_order(__order: memory_order) -> memory_order {
    // Avoid switch statement to make this a constexpr.
    if __order == memory_order_release {
        memory_order_relaxed
    } else if __order == memory_order_acq_rel {
        memory_order_acquire
    } else {
        __order
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_strong<_Tp: Copy>(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
    __expected: *mut _Tp,
    __value: _Tp,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __Cr___atomic_cas_with_clear_padding_T_T_Lambda_ref_45_a9efd::<_Tp>(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_Lambda::<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>> {
            __a,
            __success,
            __failure,
            _of: std::marker::PhantomData,
        },
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __cxx_atomic_compare_exchange_strong___cxx_atomic_base_impl_FreelistHead_ptr<T: Copy, const N: usize>(
    __a: *mut __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    __expected: *mut SegmentedTable_FreelistHead<T, N>,
    __value: SegmentedTable_FreelistHead<T, N>,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding_FreelistHead_ptr::<T, N>(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_strong_Lambda::<
            SegmentedTable_FreelistHead<T, N>,
            __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
        > {
            __a,
            __success,
            __failure,
            _of: std::marker::PhantomData,
        },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_strong_Lambda<_Tp, T> {
    pub __a: *mut T,
    pub __success: memory_order,
    pub __failure: memory_order,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type __cxx_atomic_compare_exchange_strong_fn_Lambda = __cxx_atomic_compare_exchange_strong_Lambda<
    Option<
        unsafe fn(
            *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
            basic_string_view<i8, char_traits_i8>,
            *const Cord,
        ),
    >,
    __Cr___cxx_atomic_base_impl_fn_5cd89,
>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_c5952 =
    __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
        __Cr___cxx_atomic_base_impl_FreelistHead_f6780,
    >;

pub type __cxx_atomic_compare_exchange_strong_V8StartupState_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<i32, __Cr___cxx_atomic_base_impl_4cd1b<i32>>;

pub type __cxx_atomic_compare_exchange_strong_usize_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<usize, __Cr___cxx_atomic_base_impl_4cd1b<usize>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_18d03 =
    __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
        __Cr___cxx_atomic_base_impl_FreelistHead_779b7,
    >;

pub type __cxx_atomic_compare_exchange_strong_u16_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<u16, __Cr___cxx_atomic_base_impl_4cd1b<u16>>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_compare_exchange_strong_215e_Lambda = __cxx_atomic_compare_exchange_strong_Lambda<
    TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    __Cr___cxx_atomic_base_impl_4cd1b<
        TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    >,
>;

#[cfg(feature = "v8")]
pub type __cxx_atomic_compare_exchange_strong_Hash_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<Name_Hash, __Cr___cxx_atomic_base_impl_4cd1b<Name_Hash>>;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_0ffb8 =
    __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
        __Cr___cxx_atomic_base_impl_FreelistHead_cd901,
    >;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_1ae26 =
    __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
        __Cr___cxx_atomic_base_impl_FreelistHead_a9651,
    >;

#[cfg(feature = "v8")]
pub type __Cr___cxx_atomic_compare_exchange_strong_FreelistHead_Lambda_159_3b2d5 =
    __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728>,
        __Cr___cxx_atomic_base_impl_FreelistHead_3358f,
    >;

pub type __cxx_atomic_compare_exchange_strong_u32_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<u32, __Cr___cxx_atomic_base_impl_4cd1b<u32>>;

pub type __cxx_atomic_compare_exchange_strong_bool_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<bool, __Cr___cxx_atomic_base_impl_4cd1b<bool>>;

pub type __cxx_atomic_compare_exchange_strong_u8_Lambda =
    __cxx_atomic_compare_exchange_strong_Lambda<u8, __Cr___cxx_atomic_base_impl_4cd1b<u8>>;

impl<_Tp: Copy> __cxx_atomic_compare_exchange_strong_Lambda<_Tp, __Cr___cxx_atomic_base_impl_4cd1b<_Tp>> {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    __cxx_atomic_compare_exchange_strong_Lambda<
        SegmentedTable_FreelistHead<T, N>,
        __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<T, N>>,
    >
{
    #[inline(always)]
    pub unsafe fn call_FreelistHead_ptr(
        this: *const Self,
        __expected_or_copy: *mut SegmentedTable_FreelistHead<T, N>,
        __value_maybe_padding_cleared: SegmentedTable_FreelistHead<T, N>,
    ) -> bool {
        rt::atomic_compare_exchange_strong(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub unsafe fn __cxx_atomic_compare_exchange_weak<_Tp: Copy>(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
    __expected: *mut _Tp,
    __value: _Tp,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __Cr___atomic_cas_with_clear_padding_T_T_Lambda_ref_45_3c6cb::<_Tp>(
        __expected,
        __value,
        &mut __cxx_atomic_compare_exchange_weak_Lambda::<_Tp> { __a, __success, __failure },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_compare_exchange_weak_Lambda<_Tp> {
    pub __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<_Tp>,
    pub __success: memory_order,
    pub __failure: memory_order,
}

#[cfg(feature = "v8")]
pub type __cxx_atomic_compare_exchange_weak_EnumSet_Flag_u16_Lambda =
    __cxx_atomic_compare_exchange_weak_Lambda<EnumSet<BackingStore_Flag, u16>>;

impl<_Tp: Copy> __cxx_atomic_compare_exchange_weak_Lambda<_Tp> {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, __expected_or_copy: *mut _Tp, __value_maybe_padding_cleared: _Tp) -> bool {
        rt::atomic_compare_exchange_weak(
            &raw mut (*(*this).__a).__a_value,
            __expected_or_copy,
            __value_maybe_padding_cleared,
            (*this).__success as i32,
            __to_failure_order((*this).__failure) as i32,
        )
    }
}

pub unsafe fn __cxx_atomic_fetch_add_i32(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<i32>,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_usize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_i32(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<i32>,
    __delta: i32,
    __order: memory_order,
) -> i32 {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_usize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
    __delta: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_usize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_usize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<usize>,
    __pattern: usize,
    __order: memory_order,
) -> usize {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}
