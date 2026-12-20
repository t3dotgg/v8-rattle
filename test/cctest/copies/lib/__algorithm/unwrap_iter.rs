//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_CodeEntry_ptr, __to_address_ScriptIdAndContext};
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::profiler::profile_generator::CodeEntry;
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    __to_address_4299, __to_address_977c, __to_address___wrap_iter_Node_ptr_ptr_0, __to_address_const_CodeEntry_ptr,
    __to_address_const_Node_ptr, __to_address_const_ScriptIdAndContext, __to_address_const_pair_u32_i32,
    __to_address_pair_u32_i32,
};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_d5f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_b0d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_u32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ScriptIdAndContext_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_u32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ScriptIdAndContext_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CodeEntry_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CodeEntry_ptr_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_d5f3 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut DefineNamedOwnICInterceptorConfig,
        __unwrapped_iter: *mut DefineNamedOwnICInterceptorConfig,
    ) -> *mut DefineNamedOwnICInterceptorConfig {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_977c(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ScriptIdAndContext_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const StackTrace_ScriptIdAndContext,
        __unwrapped_iter: *const StackTrace_ScriptIdAndContext,
    ) -> *const StackTrace_ScriptIdAndContext {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ScriptIdAndContext(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __unwrapped_iter: *mut *mut AllocationProfile_Node,
    ) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Node_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_u32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut pair_u32_i32, __unwrapped_iter: *mut pair_u32_i32) -> *mut pair_u32_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_u32_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut AllocationProfile_Node,
        __unwrapped_iter: *const *mut AllocationProfile_Node,
    ) -> *const *mut AllocationProfile_Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ScriptIdAndContext_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut StackTrace_ScriptIdAndContext,
        __unwrapped_iter: *mut StackTrace_ScriptIdAndContext,
    ) -> *mut StackTrace_ScriptIdAndContext {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ScriptIdAndContext(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CodeEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut CodeEntry,
        __unwrapped_iter: *mut *mut CodeEntry,
    ) -> *mut *mut CodeEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CodeEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CodeEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut CodeEntry,
        __unwrapped_iter: *const *mut CodeEntry,
    ) -> *const *mut CodeEntry {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CodeEntry_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_d5f3 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut DefineNamedOwnICInterceptorConfig) -> *mut DefineNamedOwnICInterceptorConfig {
        __to_address_977c(__i)
    }
}

impl __unwrap_iter_impl_b0d1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const DefineNamedOwnICInterceptorConfig) -> *const DefineNamedOwnICInterceptorConfig {
        __to_address_4299(__i)
    }
}

impl __unwrap_iter_impl_const_pair_u32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_u32_i32) -> *const pair_u32_i32 { __to_address_const_pair_u32_i32(__i) }
}

impl __unwrap_iter_impl_const_ScriptIdAndContext_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const StackTrace_ScriptIdAndContext) -> *const StackTrace_ScriptIdAndContext {
        __to_address_const_ScriptIdAndContext(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_Node_ptr_ptr_5c006) -> *mut *mut AllocationProfile_Node {
        __to_address___wrap_iter_Node_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_pair_u32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_u32_i32) -> *mut pair_u32_i32 { __to_address_pair_u32_i32(__i) }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut AllocationProfile_Node) -> *const *mut AllocationProfile_Node {
        __to_address_const_Node_ptr(__i)
    }
}

impl __unwrap_iter_impl_ScriptIdAndContext_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut StackTrace_ScriptIdAndContext) -> *mut StackTrace_ScriptIdAndContext {
        __to_address_ScriptIdAndContext(__i)
    }
}

impl __unwrap_iter_impl_CodeEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut CodeEntry) -> *mut *mut CodeEntry { __to_address_CodeEntry_ptr(__i) }
}

impl __unwrap_iter_impl_const_CodeEntry_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut CodeEntry) -> *const *mut CodeEntry {
        __to_address_const_CodeEntry_ptr(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_1ef0(
    __i: *mut DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    __unwrap_iter_impl_d5f3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8021(
    __i: *const DefineNamedOwnICInterceptorConfig,
) -> *const DefineNamedOwnICInterceptorConfig {
    __unwrap_iter_impl_b0d1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a15e(__i: *const pair_u32_i32) -> *const pair_u32_i32 {
    __unwrap_iter_impl_const_pair_u32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5a11(__i: *const StackTrace_ScriptIdAndContext) -> *const StackTrace_ScriptIdAndContext {
    __unwrap_iter_impl_const_ScriptIdAndContext_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_07b1(__i: __Cr___wrap_iter_Node_ptr_ptr_5c006) -> *mut *mut AllocationProfile_Node {
    __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_pair_u32_i32_ptr_8d18(__i: *mut pair_u32_i32) -> *mut pair_u32_i32 {
    __unwrap_iter_impl_pair_u32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_320b(__i: *const *mut AllocationProfile_Node) -> *const *mut AllocationProfile_Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a2d(__i: *mut StackTrace_ScriptIdAndContext) -> *mut StackTrace_ScriptIdAndContext {
    __unwrap_iter_impl_ScriptIdAndContext_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e55f(__i: *mut *mut CodeEntry) -> *mut *mut CodeEntry {
    __unwrap_iter_impl_CodeEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_454e(__i: *const *mut CodeEntry) -> *const *mut CodeEntry {
    __unwrap_iter_impl_const_CodeEntry_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_07c6(
    __orig_iter: *mut DefineNamedOwnICInterceptorConfig,
    __iter: *mut DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    __unwrap_iter_impl_d5f3::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ac9b(
    __orig_iter: *const StackTrace_ScriptIdAndContext,
    __iter: *const StackTrace_ScriptIdAndContext,
) -> *const StackTrace_ScriptIdAndContext {
    __unwrap_iter_impl_const_ScriptIdAndContext_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0005(
    __orig_iter: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __iter: *mut *mut AllocationProfile_Node,
) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_pair_u32_i32_ptr_fa2c(
    __orig_iter: *mut pair_u32_i32,
    __iter: *mut pair_u32_i32,
) -> *mut pair_u32_i32 {
    __unwrap_iter_impl_pair_u32_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_148a(
    __orig_iter: *const *mut AllocationProfile_Node,
    __iter: *const *mut AllocationProfile_Node,
) -> *const *mut AllocationProfile_Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8b2f(
    __orig_iter: *mut StackTrace_ScriptIdAndContext,
    __iter: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    __unwrap_iter_impl_ScriptIdAndContext_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_66c5(__orig_iter: *mut *mut CodeEntry, __iter: *mut *mut CodeEntry) -> *mut *mut CodeEntry {
    __unwrap_iter_impl_CodeEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8187(
    __orig_iter: *const *mut CodeEntry,
    __iter: *const *mut CodeEntry,
) -> *const *mut CodeEntry {
    __unwrap_iter_impl_const_CodeEntry_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}
